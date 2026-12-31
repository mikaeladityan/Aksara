//! Sign-in and registration with Google (BR16 to BR20, BR25). No transaction is open during the
//! call to Google (C04).

use std::net::IpAddr;

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use secrecy::{ExposeSecret, SecretString};
use sha2::{Digest, Sha256};
use sqlx::PgConnection;
use subtle::ConstantTimeEq;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

use super::{
    Client, PortalActor, PortalAuthService, SignedIn, open_session, record, record_failure,
    same_password, usable,
};
use crate::modules::portal::auth::{
    error::PortalAuthError,
    google::{ClaimError, GoogleIdentity, GoogleSignIn},
    repository,
};
use platform::{
    auth::{GoogleFlowClaims, GoogleLinkClaims, password, random_bytes},
    oidc::ExchangeError,
};

/// Life of the flow token and of the link challenge (flow.md).
const FLOW_LIFE: Duration = Duration::minutes(10);
/// Times a first sign-in is tried again after it lost a race with its twin.
const ATTEMPTS: u8 = 3;

pub(in crate::modules::portal::auth) struct FinishGoogleInput {
    pub code: SecretString,
    pub state: String,
    pub flow_token: String,
    pub client: Client,
}

pub(in crate::modules::portal::auth) struct LinkGoogleInput {
    pub challenge_token: String,
    pub password: SecretString,
    pub client: Client,
}

pub(in crate::modules::portal::auth) struct GoogleStart {
    pub authorization_url: String,
    pub flow_token: String,
}

pub(in crate::modules::portal::auth) enum GoogleOutcome {
    SignedIn(SignedIn),
    /// The email has an account with a password: the person enters it once (BR19).
    LinkRequired {
        challenge_token: String,
        email: String,
    },
}

impl PortalAuthService {
    /// The Google page to open, and the flow to keep until Google returns.
    ///
    /// Errors: `GoogleUnavailable` without a client; the limit errors.
    pub(in crate::modules::portal::auth) async fn start_google(
        &self,
        ip: Option<IpAddr>,
    ) -> Result<GoogleStart, PortalAuthError> {
        self.check_ip_limit(ip).await?;
        let google = self.google()?;
        let flow = GoogleFlowClaims {
            state: random_text()?,
            nonce: random_text()?,
            verifier: SecretString::from(random_text()?),
        };
        let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(flow.verifier.expose_secret()));
        let authorization_url = google
            .authorization_url(&flow.state, &flow.nonce, &challenge)
            .map_err(|_| PortalAuthError::GoogleUnavailable)?;
        let now = OffsetDateTime::now_utc();
        let flow_token = self.tokens.issue_google_flow(&flow, now, now + FLOW_LIFE)?;
        Ok(GoogleStart {
            authorization_url,
            flow_token,
        })
    }

    /// Trades the code of Google for a session, a new account, or a link challenge.
    ///
    /// Errors: `GoogleFlowInvalid` for a forged, ended, or foreign return; `GoogleUnavailable`;
    /// `GoogleEmailUnverified`; `GoogleConfirmEmail`; `GoogleOtherIdentity`; the limit errors.
    pub(in crate::modules::portal::auth) async fn finish_google(
        &self,
        input: FinishGoogleInput,
    ) -> Result<GoogleOutcome, PortalAuthError> {
        self.check_ip_limit(input.client.ip).await?;
        let google = self.google()?;
        let flow = self
            .tokens
            .verify_google_flow(&input.flow_token)
            .map_err(|_| PortalAuthError::GoogleFlowInvalid)?;
        if !bool::from(flow.state.as_bytes().ct_eq(input.state.as_bytes())) {
            return Err(PortalAuthError::GoogleFlowInvalid);
        }
        let id_token = google
            .exchanger
            .exchange(&input.code, &flow.verifier)
            .await
            .map_err(|error| match error {
                ExchangeError::Refused => PortalAuthError::GoogleFlowInvalid,
                ExchangeError::Unavailable => PortalAuthError::GoogleUnavailable,
            })?;
        let now = OffsetDateTime::now_utc().unix_timestamp();
        let identity =
            google
                .identity(&id_token, &flow.nonce, now)
                .map_err(|error| match error {
                    ClaimError::Invalid => PortalAuthError::GoogleFlowInvalid,
                    ClaimError::UnverifiedEmail => PortalAuthError::GoogleEmailUnverified,
                })?;
        for _ in 0..ATTEMPTS {
            if let Some(outcome) = self.sign_in_identity(&identity, &input.client).await? {
                return Ok(outcome);
            }
        }
        Err(PortalAuthError::GoogleFlowInvalid)
    }

    /// Adds the Google identity of a challenge to its account and starts a session (BR19).
    ///
    /// Errors: `ChallengeExpired`, also after a password change; `InvalidCredentials` for a wrong
    /// password or a locked account, which counts for BR8; `GoogleOtherIdentity`; the limit errors.
    pub(in crate::modules::portal::auth) async fn link_google(
        &self,
        input: LinkGoogleInput,
    ) -> Result<SignedIn, PortalAuthError> {
        self.check_ip_limit(input.client.ip).await?;
        let claims = self
            .tokens
            .verify_google_link(&input.challenge_token)
            .map_err(|_| PortalAuthError::ChallengeExpired)?;
        let account = repository::find_account_by_id(&self.db, claims.account_id)
            .await?
            .filter(|account| account.password_changed_at == Some(claims.password_changed_at))
            .ok_or(PortalAuthError::ChallengeExpired)?;
        let Some((account, stored)) = usable(account) else {
            password::verify_dummy(input.password).await;
            return Err(PortalAuthError::InvalidCredentials);
        };
        // As in `login`: the verify runs with no transaction and no row lock (S22).
        let right = password::verify(input.password, stored).await;

        let mut tx = self.db.begin().await?;
        let current = repository::lock_account_by_id(&mut tx, account.id)
            .await?
            .ok_or(PortalAuthError::ChallengeExpired)?;
        if !same_password(&current, &account) {
            return Err(PortalAuthError::ChallengeExpired);
        }
        if current.locked {
            return Err(PortalAuthError::InvalidCredentials);
        }
        let actor = PortalActor::new(current.id, [], false);
        if !right {
            record_failure(&mut tx, &actor, "portal_auth.google_link_failed").await?;
            tx.commit().await?; // the failure count must survive the refused link
            return Err(PortalAuthError::InvalidCredentials);
        }
        match repository::find_identity_subject(&mut *tx, current.id).await? {
            Some(subject) if subject == claims.subject => {}
            Some(_) => return Err(PortalAuthError::GoogleOtherIdentity),
            None => {
                if !repository::insert_identity(&mut tx, &claims.subject, current.id).await? {
                    return Err(PortalAuthError::GoogleOtherIdentity);
                }
                let action = "portal_auth.google_linked";
                record(&mut tx, &actor, action, current.id, None).await?;
            }
        }
        repository::record_login(&mut *tx, current.id).await?;
        let session = open_session(&mut tx, &actor, &input.client, "google_link").await?;
        tx.commit().await?;
        self.signed_in(&session)
    }

    /// One try in one transaction. `None` means that a twin sign-in wrote the same account or
    /// identity first: the next try reads it (AB8).
    async fn sign_in_identity(
        &self,
        identity: &GoogleIdentity,
        client: &Client,
    ) -> Result<Option<GoogleOutcome>, PortalAuthError> {
        let mut tx = self.db.begin().await?;
        if let Some(id) = repository::find_identity_account(&mut *tx, &identity.subject).await? {
            repository::lock_account_by_id(&mut tx, id).await?;
            return self.open_google_session(tx, id, client).await.map(Some);
        }
        if let Some(found) = repository::find_account_by_email(&mut *tx, &identity.email).await? {
            repository::lock_account_by_id(&mut tx, found.id).await?;
            return match repository::find_identity_subject(&mut *tx, found.id).await? {
                Some(subject) if subject == identity.subject => self
                    .open_google_session(tx, found.id, client)
                    .await
                    .map(Some),
                Some(_) => Err(PortalAuthError::GoogleOtherIdentity),
                None => self.link_challenge(found.id, found.password_changed_at, identity),
            };
        }
        // Nothing is written: the mail link proves the address first (BR28).
        if !identity.owns_address {
            return Err(PortalAuthError::GoogleConfirmEmail);
        }
        let id = Uuid::now_v7();
        if !create_account(&mut tx, id, identity).await? {
            return Ok(None);
        }
        self.open_google_session(tx, id, client).await.map(Some)
    }

    async fn open_google_session(
        &self,
        mut tx: sqlx::Transaction<'_, sqlx::Postgres>,
        account_id: Uuid,
        client: &Client,
    ) -> Result<GoogleOutcome, PortalAuthError> {
        let actor = PortalActor::new(account_id, [], false);
        repository::stamp_login(&mut tx, account_id).await?;
        let session = open_session(&mut tx, &actor, client, "google").await?;
        tx.commit().await?;
        self.signed_in(&session).map(GoogleOutcome::SignedIn)
    }

    /// Nothing is written: the password of the account decides first (AB6).
    fn link_challenge(
        &self,
        account_id: Uuid,
        password_changed_at: Option<OffsetDateTime>,
        identity: &GoogleIdentity,
    ) -> Result<Option<GoogleOutcome>, PortalAuthError> {
        // An account without a password always has its identity (BR20).
        let password_changed_at =
            password_changed_at.ok_or(PortalAuthError::GoogleOtherIdentity)?;
        let claims = GoogleLinkClaims {
            account_id,
            password_changed_at,
            subject: identity.subject.clone(),
        };
        let now = OffsetDateTime::now_utc();
        let challenge_token = self
            .tokens
            .issue_google_link(&claims, now, now + FLOW_LIFE)?;
        Ok(Some(GoogleOutcome::LinkRequired {
            challenge_token,
            email: identity.email.clone(),
        }))
    }

    fn google(&self) -> Result<&GoogleSignIn, PortalAuthError> {
        self.google
            .as_ref()
            .ok_or(PortalAuthError::GoogleUnavailable)
    }
}

/// A new account from Google, with its identity and audit row (BR17). `false` when the email or the
/// `sub` is taken meanwhile.
async fn create_account(
    conn: &mut PgConnection,
    id: Uuid,
    identity: &GoogleIdentity,
) -> Result<bool, PortalAuthError> {
    let email = &identity.email;
    if !repository::insert_account(conn, id, email, &identity.name, None).await?
        || !repository::insert_identity(conn, &identity.subject, id).await?
    {
        return Ok(false);
    }
    repository::delete_registration_of(conn, email).await?;
    let actor = PortalActor::new(id, [], false);
    let payload = serde_json::json!({ "method": "google" });
    let action = "portal_auth.account_created";
    record(conn, &actor, action, id, Some(payload)).await?;
    Ok(true)
}

/// 32 random bytes as text: a `state`, a `nonce`, or a PKCE verifier of 43 characters.
fn random_text() -> Result<String, PortalAuthError> {
    Ok(URL_SAFE_NO_PAD.encode(random_bytes::<32>()?))
}
