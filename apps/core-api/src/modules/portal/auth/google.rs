//! The settings of Google and the check of its ID token (ADR 0021). The token comes straight from
//! the token endpoint over TLS, so its signature is not checked; an ID token from a browser is never
//! accepted.

use std::sync::Arc;

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use platform::oidc::{CodeExchanger, HttpCodeExchanger};
use secrecy::{ExposeSecret, SecretString};
use serde::Deserialize;
use serde_json::Value;
use subtle::ConstantTimeEq;
use url::Url;
use validator::ValidateEmail;

use crate::config::{Config, GOOGLE_ISSUER};

/// The token endpoint of the real Google.
const GOOGLE_TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
/// The page of the Portal BFF that Google returns to (ui.md).
const CALLBACK_PATH: &str = "/login/google/callback";
const NAME_MAX_CHARS: usize = 120;

/// Google sign-in as this process offers it.
#[derive(Clone)]
pub(crate) struct GoogleSignIn {
    pub(super) exchanger: Arc<dyn CodeExchanger>,
    client_id: String,
    issuer: String,
    redirect_uri: String,
}

/// Who Google says signed in.
pub(super) struct GoogleIdentity {
    pub subject: String,
    /// Lower case.
    pub email: String,
    pub name: String,
    /// A `gmail.com` address, or a Workspace one (`hd`). For any other, the verification of Google
    /// can be older than the owner of the mailbox (BR28).
    pub owns_address: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ClaimError {
    /// The token cannot be read, or it was not made for this flow.
    Invalid,
    /// Google did not verify the email (BR18).
    UnverifiedEmail,
}

#[derive(Deserialize)]
struct Claims {
    #[serde(default)]
    iss: String,
    #[serde(default)]
    aud: String,
    exp: i64,
    #[serde(default)]
    nonce: String,
    #[serde(default)]
    sub: String,
    #[serde(default)]
    email: String,
    #[serde(default)]
    email_verified: Value,
    #[serde(default)]
    name: String,
    #[serde(default)]
    hd: String,
}

impl GoogleSignIn {
    /// `None` when the configuration has no Google client.
    pub(crate) fn from_config(config: &Config) -> anyhow::Result<Option<Self>> {
        let Some(client) = &config.google else {
            return Ok(None);
        };
        let token_url = if client.issuer == GOOGLE_ISSUER {
            GOOGLE_TOKEN_URL.to_owned()
        } else {
            format!("{}/token", client.issuer)
        };
        let redirect_uri = format!("{}{CALLBACK_PATH}", config.portal_origin);
        let exchanger = HttpCodeExchanger::new(
            token_url,
            client.client_id.clone(),
            client.client_secret.clone(),
            redirect_uri.clone(),
        )?;
        Ok(Some(Self {
            exchanger: Arc::new(exchanger),
            client_id: client.client_id.clone(),
            issuer: client.issuer.clone(),
            redirect_uri,
        }))
    }

    /// The same settings with another token endpoint, for tests.
    pub(super) fn with_exchanger(mut self, exchanger: Arc<dyn CodeExchanger>) -> Self {
        self.exchanger = exchanger;
        self
    }

    /// The address of the Google page that starts a code flow with PKCE.
    pub(super) fn authorization_url(
        &self,
        state: &str,
        nonce: &str,
        code_challenge: &str,
    ) -> Result<String, url::ParseError> {
        let mut url = Url::parse(&format!("{}/o/oauth2/v2/auth", self.issuer))?;
        url.query_pairs_mut()
            .append_pair("client_id", &self.client_id)
            .append_pair("redirect_uri", &self.redirect_uri)
            .append_pair("response_type", "code")
            .append_pair("scope", "openid email profile")
            .append_pair("state", state)
            .append_pair("nonce", nonce)
            .append_pair("code_challenge", code_challenge)
            .append_pair("code_challenge_method", "S256");
        Ok(url.into())
    }

    /// Checks `iss`, `aud`, `exp`, `nonce`, and `email_verified`, and reads the identity (S20,
    /// S23). `now` is in Unix seconds.
    pub(super) fn identity(
        &self,
        id_token: &SecretString,
        nonce: &str,
        now: i64,
    ) -> Result<GoogleIdentity, ClaimError> {
        let claims = read_claims(id_token).ok_or(ClaimError::Invalid)?;
        // Google names itself with and without the scheme.
        let issuer_fits = claims.iss == self.issuer
            || (self.issuer == GOOGLE_ISSUER && claims.iss == "accounts.google.com");
        let nonce_fits = bool::from(claims.nonce.as_bytes().ct_eq(nonce.as_bytes()));
        if !issuer_fits || claims.aud != self.client_id || claims.exp <= now || !nonce_fits {
            return Err(ClaimError::Invalid);
        }
        if claims.email_verified != Value::Bool(true) && claims.email_verified != "true" {
            return Err(ClaimError::UnverifiedEmail);
        }
        let email = claims.email.trim().to_lowercase();
        // The check of the request DTOs: the address is stored and gets mail (S23).
        let email_fits = (3..=254).contains(&email.chars().count()) && email.validate_email();
        if !(1..=255).contains(&claims.sub.chars().count()) || !email_fits {
            return Err(ClaimError::Invalid);
        }
        Ok(GoogleIdentity {
            subject: claims.sub,
            name: display_name(&claims.name, &email),
            owns_address: email.ends_with("@gmail.com") || !claims.hd.trim().is_empty(),
            email,
        })
    }
}

fn read_claims(id_token: &SecretString) -> Option<Claims> {
    let mut parts = id_token.expose_secret().split('.');
    let (_, payload, _, None) = (parts.next()?, parts.next()?, parts.next()?, parts.next()) else {
        return None;
    };
    let bytes = URL_SAFE_NO_PAD.decode(payload.trim_end_matches('=')).ok()?;
    serde_json::from_slice(&bytes).ok()
}

/// The name of Google, cut to the column. Without one, the part of the email before `@`.
fn display_name(name: &str, email: &str) -> String {
    let cut = |text: &str| {
        let clean: String = text.trim().chars().filter(|c| !c.is_control()).collect();
        let short: String = clean.chars().take(NAME_MAX_CHARS).collect();
        short.trim().to_owned()
    };
    let chosen = cut(name);
    if !chosen.is_empty() {
        return chosen;
    }
    let local = cut(email.split('@').next().unwrap_or_default());
    if local.is_empty() { cut(email) } else { local }
}
