use anyhow::Context;
use pasetors::{
    Local,
    claims::{Claims, ClaimsValidationRules},
    keys::SymmetricKey,
    local,
    token::UntrustedToken,
    version4::V4,
};
use secrecy::{ExposeSecret, SecretString};
use serde_json::Value;
use time::{OffsetDateTime, format_description::well_known::Rfc3339};
use uuid::Uuid;

use crate::{error::AppError, redact::redacted_debug};

/// The PASETO implicit assertion of each token kind (S20). It is authenticated but not sent, so a
/// token made for another kind does not decrypt. One `TOKEN_KEY` serves every kind.
const ADMIN_AUDIENCE: &[u8] = b"aksara:admin";
/// The step between a right password and a right code. It opens no route.
const ADMIN_MFA_AUDIENCE: &[u8] = b"aksara:admin-mfa";
const PORTAL_AUDIENCE: &[u8] = b"aksara:portal";
/// The two mail links of the Portal (ADR 0021). Each opens only the step of its own mail.
const REGISTRATION_LINK_AUDIENCE: &[u8] = b"aksara:portal-registration-link";
const RESET_LINK_AUDIENCE: &[u8] = b"aksara:portal-reset-link";
/// The Google round trip, and the step that links Google to an account with a password.
const GOOGLE_FLOW_AUDIENCE: &[u8] = b"aksara:portal-google-flow";
const GOOGLE_LINK_AUDIENCE: &[u8] = b"aksara:portal-google-link";
const KEY_BYTES: usize = 32;

/// A token could not be made. Typed so no module error wraps `anyhow` (E05).
#[derive(Debug, thiserror::Error)]
pub enum TokenError {
    #[error("could not format a token time")]
    Time(#[from] time::error::Format),
    /// The PASETO library refused a claim or the encryption. The text names the step, never a value.
    #[error("could not build the token: {0}")]
    Paseto(String),
    /// A stored secret names a key that this process does not have (a removed `MFA_KEY_PREVIOUS`).
    #[error("no key with the id {0}")]
    UnknownKey(String),
}

/// What a verified access token holds. The permissions are never in the token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionClaims {
    pub sid: Uuid,
    pub expires_at: OffsetDateTime,
}

/// What a verified MFA challenge holds: the `Account` whose password was right, and the revision of
/// that password. A password change makes every earlier challenge useless.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MfaChallengeClaims {
    pub account_id: Uuid,
    pub password_changed_at: OffsetDateTime,
}

/// What the Google flow keeps in the browser between the two steps: `state`, `nonce`, and the
/// PKCE verifier.
#[derive(Clone)]
pub struct GoogleFlowClaims {
    pub state: String,
    pub nonce: String,
    pub verifier: SecretString,
}

/// What the link step needs: the account, the revision of its password (a change makes the
/// challenge useless), and the `sub` of the Google identity to add.
#[derive(Clone)]
pub struct GoogleLinkClaims {
    pub account_id: Uuid,
    pub password_changed_at: OffsetDateTime,
    pub subject: String,
}

redacted_debug!(GoogleFlowClaims, GoogleLinkClaims);

/// Issues and verifies PASETO `v4.local` tokens. Cheap to clone.
///
/// Each kind has its own issue and verify pair with its own implicit assertion, so a caller cannot
/// verify one kind with the method of another (S20, AB6). Postgres stays the authority for a
/// session: a token only names it.
#[derive(Clone)]
pub struct TokenCodec {
    key: SymmetricKey<V4>,
}

impl TokenCodec {
    /// `key` is 64 hex characters (32 bytes). The error never carries the key.
    pub fn new(key: &SecretString) -> anyhow::Result<Self> {
        Ok(Self {
            key: symmetric_key("TOKEN_KEY", key)?,
        })
    }

    /// Makes an Internal Admin access token for the session `sid`. `expires_at` is the absolute
    /// end of the session. The payload is `sid`, `iat`, and `exp`, nothing else.
    pub fn issue(
        &self,
        sid: Uuid,
        issued_at: OffsetDateTime,
        expires_at: OffsetDateTime,
    ) -> Result<String, TokenError> {
        self.seal(
            ADMIN_AUDIENCE,
            issued_at,
            expires_at,
            [("sid", sid.to_string().into())],
        )
    }

    /// Any failure (bad format, wrong key, wrong kind, expired, tampered) is 401.
    pub fn verify(&self, token: &str) -> Result<SessionClaims, AppError> {
        let claims = self.open(ADMIN_AUDIENCE, token)?;
        Ok(SessionClaims {
            sid: claims.uuid("sid")?,
            expires_at: claims.time("exp")?,
        })
    }

    /// Makes the challenge that `POST /admin/auth/mfa` needs. It names no session.
    pub fn issue_mfa_challenge(
        &self,
        claims: &MfaChallengeClaims,
        issued_at: OffsetDateTime,
        expires_at: OffsetDateTime,
    ) -> Result<String, TokenError> {
        self.seal(
            ADMIN_MFA_AUDIENCE,
            issued_at,
            expires_at,
            [
                ("aid", claims.account_id.to_string().into()),
                (
                    "pwd_at",
                    claims.password_changed_at.format(&Rfc3339)?.into(),
                ),
            ],
        )
    }

    /// Any failure is 401. The caller maps it to its own code.
    pub fn verify_mfa_challenge(&self, token: &str) -> Result<MfaChallengeClaims, AppError> {
        let claims = self.open(ADMIN_MFA_AUDIENCE, token)?;
        Ok(MfaChallengeClaims {
            account_id: claims.uuid("aid")?,
            password_changed_at: claims.time("pwd_at")?,
        })
    }

    /// Makes a Portal access token for the session `sid`, like `issue` for the Admin one.
    pub fn issue_portal_session(
        &self,
        sid: Uuid,
        issued_at: OffsetDateTime,
        expires_at: OffsetDateTime,
    ) -> Result<String, TokenError> {
        self.seal(
            PORTAL_AUDIENCE,
            issued_at,
            expires_at,
            [("sid", sid.to_string().into())],
        )
    }

    /// Any failure is 401.
    pub fn verify_portal_session(&self, token: &str) -> Result<SessionClaims, AppError> {
        let claims = self.open(PORTAL_AUDIENCE, token)?;
        Ok(SessionClaims {
            sid: claims.uuid("sid")?,
            expires_at: claims.time("exp")?,
        })
    }

    /// Seals the id of a `portal_registrations` row into the confirmation link.
    pub fn issue_registration_link(
        &self,
        id: Uuid,
        issued_at: OffsetDateTime,
        expires_at: OffsetDateTime,
    ) -> Result<String, TokenError> {
        self.seal_id(REGISTRATION_LINK_AUDIENCE, id, issued_at, expires_at)
    }

    /// Returns the row id. Any failure is 401; the caller maps it to `link_invalid`.
    pub fn verify_registration_link(&self, token: &str) -> Result<Uuid, AppError> {
        self.open(REGISTRATION_LINK_AUDIENCE, token)?.uuid("id")
    }

    /// Seals the id of a `portal_password_resets` row into the reset link.
    pub fn issue_reset_link(
        &self,
        id: Uuid,
        issued_at: OffsetDateTime,
        expires_at: OffsetDateTime,
    ) -> Result<String, TokenError> {
        self.seal_id(RESET_LINK_AUDIENCE, id, issued_at, expires_at)
    }

    /// Returns the row id. Any failure is 401; the caller maps it to `link_invalid`.
    pub fn verify_reset_link(&self, token: &str) -> Result<Uuid, AppError> {
        self.open(RESET_LINK_AUDIENCE, token)?.uuid("id")
    }

    pub fn issue_google_flow(
        &self,
        claims: &GoogleFlowClaims,
        issued_at: OffsetDateTime,
        expires_at: OffsetDateTime,
    ) -> Result<String, TokenError> {
        self.seal(
            GOOGLE_FLOW_AUDIENCE,
            issued_at,
            expires_at,
            [
                ("state", claims.state.clone().into()),
                ("nonce", claims.nonce.clone().into()),
                ("verifier", claims.verifier.expose_secret().into()),
            ],
        )
    }

    /// Any failure is 401.
    pub fn verify_google_flow(&self, token: &str) -> Result<GoogleFlowClaims, AppError> {
        let claims = self.open(GOOGLE_FLOW_AUDIENCE, token)?;
        Ok(GoogleFlowClaims {
            state: claims.text("state")?.to_owned(),
            nonce: claims.text("nonce")?.to_owned(),
            verifier: SecretString::from(claims.text("verifier")?.to_owned()),
        })
    }

    pub fn issue_google_link(
        &self,
        claims: &GoogleLinkClaims,
        issued_at: OffsetDateTime,
        expires_at: OffsetDateTime,
    ) -> Result<String, TokenError> {
        self.seal(
            GOOGLE_LINK_AUDIENCE,
            issued_at,
            expires_at,
            [
                ("aid", claims.account_id.to_string().into()),
                (
                    "pwd_at",
                    claims.password_changed_at.format(&Rfc3339)?.into(),
                ),
                // Not `sub`: PASETO reserves that name.
                ("google_sub", claims.subject.clone().into()),
            ],
        )
    }

    /// Any failure is 401; the caller maps it to `challenge_expired`.
    pub fn verify_google_link(&self, token: &str) -> Result<GoogleLinkClaims, AppError> {
        let claims = self.open(GOOGLE_LINK_AUDIENCE, token)?;
        Ok(GoogleLinkClaims {
            account_id: claims.uuid("aid")?,
            password_changed_at: claims.time("pwd_at")?,
            subject: claims.text("google_sub")?.to_owned(),
        })
    }

    fn seal_id(
        &self,
        audience: &[u8],
        id: Uuid,
        issued_at: OffsetDateTime,
        expires_at: OffsetDateTime,
    ) -> Result<String, TokenError> {
        self.seal(
            audience,
            issued_at,
            expires_at,
            [("id", id.to_string().into())],
        )
    }

    /// Encrypts `iat`, `exp`, and `extra` under the implicit assertion `audience`.
    fn seal<const N: usize>(
        &self,
        audience: &[u8],
        issued_at: OffsetDateTime,
        expires_at: OffsetDateTime,
        extra: [(&str, Value); N],
    ) -> Result<String, TokenError> {
        let paseto =
            |step: &str, e: pasetors::errors::Error| TokenError::Paseto(format!("{step}: {e}"));
        let mut claims = Claims::new().map_err(|e| paseto("claims", e))?;
        // `Claims::new` also sets `nbf`. The payload holds only the claims of its kind (BR12).
        claims.remove_claim("nbf");
        claims
            .issued_at(&issued_at.format(&Rfc3339)?)
            .map_err(|e| paseto("iat", e))?;
        claims
            .expiration(&expires_at.format(&Rfc3339)?)
            .map_err(|e| paseto("exp", e))?;
        for (name, value) in extra {
            claims
                .add_additional(name, value)
                .map_err(|e| paseto(name, e))?;
        }
        local::encrypt(&self.key, &claims, None, Some(audience)).map_err(|e| paseto("encrypt", e))
    }

    /// Decrypts under `audience` and checks `exp`. Every failure is one answer: 401.
    fn open(&self, audience: &[u8], token: &str) -> Result<Opened, AppError> {
        let untrusted =
            UntrustedToken::<Local, V4>::try_from(token).map_err(|_| AppError::Unauthorized)?;
        // `exp` is still checked. `iat` and `nbf` are not: the payload has no `nbf`, and a
        // few seconds of skew between instances must not reject a new token.
        let mut rules = ClaimsValidationRules::new();
        rules.disable_valid_at();
        let trusted = local::decrypt(&self.key, &untrusted, &rules, None, Some(audience))
            .map_err(|_| AppError::Unauthorized)?;
        let claims = trusted.payload_claims().ok_or(AppError::Unauthorized)?;
        Ok(Opened(claims.clone()))
    }
}

/// The claims of a token that decrypted. Each reader answers 401 for a missing or odd claim.
struct Opened(Claims);

impl Opened {
    fn value(&self, name: &str) -> Result<&Value, AppError> {
        self.0.get_claim(name).ok_or(AppError::Unauthorized)
    }

    fn text(&self, name: &str) -> Result<&str, AppError> {
        self.value(name)?.as_str().ok_or(AppError::Unauthorized)
    }

    fn uuid(&self, name: &str) -> Result<Uuid, AppError> {
        Uuid::parse_str(self.text(name)?).map_err(|_| AppError::Unauthorized)
    }

    fn time(&self, name: &str) -> Result<OffsetDateTime, AppError> {
        OffsetDateTime::parse(self.text(name)?, &Rfc3339).map_err(|_| AppError::Unauthorized)
    }
}

/// Reads a 32-byte key from hex. The error names the variable, never the value.
pub(super) fn symmetric_key(name: &str, key: &SecretString) -> anyhow::Result<SymmetricKey<V4>> {
    let bytes = decode_hex(key.expose_secret()).with_context(|| {
        format!("{name} must be 64 hex characters (32 bytes); make one with `openssl rand -hex 32`")
    })?;
    SymmetricKey::<V4>::from(&bytes)
        .map_err(|_| anyhow::anyhow!("{name} is not a valid 32-byte key"))
}

/// Decodes exactly `KEY_BYTES` bytes from lower or upper case hex. The error names no input.
fn decode_hex(input: &str) -> anyhow::Result<Vec<u8>> {
    anyhow::ensure!(input.len() == KEY_BYTES * 2, "wrong length");
    anyhow::ensure!(input.is_ascii(), "not hex");
    input
        .as_bytes()
        .chunks(2)
        .map(|pair| {
            let text = std::str::from_utf8(pair)?;
            Ok(u8::from_str_radix(text, 16)?)
        })
        .collect()
}
