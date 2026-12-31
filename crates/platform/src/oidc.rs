//! The authorization code exchange with an OpenID provider (ADR 0021). The provider answers over
//! TLS, straight to the API. The caller checks the claims of the ID token.

use std::{future::Future, pin::Pin, sync::Arc, time::Duration};

use secrecy::{ExposeSecret, SecretString};
use serde::Deserialize;

use crate::redact::redacted_debug;

/// Bound of the whole exchange (C04).
const TIMEOUT: Duration = Duration::from_secs(5);
/// A token answer is a few KiB. More is not read (S23).
const MAX_ANSWER_BYTES: usize = 64 * 1024;

/// Why the provider gave no ID token. No variant carries the code, a token, or the answer (S03).
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ExchangeError {
    /// The provider answered 400: the code or the verifier is not accepted.
    #[error("the provider refused the code")]
    Refused,
    /// No answer in time, a server error, a redirect, or an answer that cannot be read.
    #[error("the provider is not available")]
    Unavailable,
}

/// The token endpoint of a provider. `HttpCodeExchanger` in production, `fakes::FakeExchanger` in
/// tests.
pub trait CodeExchanger: Send + Sync {
    /// Trades the code of one sign-in for its ID token.
    fn exchange<'a>(
        &'a self,
        code: &'a SecretString,
        verifier: &'a SecretString,
    ) -> Pin<Box<dyn Future<Output = Result<SecretString, ExchangeError>> + Send + 'a>>;
}

#[derive(Clone)]
pub struct HttpCodeExchanger {
    client: reqwest::Client,
    token_url: String,
    client_id: String,
    client_secret: SecretString,
    redirect_uri: String,
}

redacted_debug!(HttpCodeExchanger);

#[derive(Deserialize)]
struct TokenAnswer {
    id_token: String,
}

impl HttpCodeExchanger {
    /// `token_url` comes from the settings, never from a request (S21). The client follows no
    /// redirect and uses the ring provider, like the rest of the tree.
    pub fn new(
        token_url: String,
        client_id: String,
        client_secret: SecretString,
        redirect_uri: String,
    ) -> anyhow::Result<Self> {
        let roots = rustls::RootCertStore {
            roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
        };
        #[expect(
            deprecated,
            reason = "ring has no post-quantum algorithms; the whole tree uses it (lettre, sqlx)"
        )]
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let tls = rustls::ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()?
            .with_root_certificates(roots)
            .with_no_client_auth();
        let client = reqwest::Client::builder()
            .tls_backend_preconfigured(tls)
            .redirect(reqwest::redirect::Policy::none())
            .timeout(TIMEOUT)
            .build()?;
        Ok(Self {
            client,
            token_url,
            client_id,
            client_secret,
            redirect_uri,
        })
    }

    async fn trade(
        &self,
        code: &SecretString,
        verifier: &SecretString,
    ) -> Result<SecretString, ExchangeError> {
        let form = [
            ("grant_type", "authorization_code"),
            ("code", code.expose_secret()),
            ("code_verifier", verifier.expose_secret()),
            ("client_id", &self.client_id),
            ("client_secret", self.client_secret.expose_secret()),
            ("redirect_uri", &self.redirect_uri),
        ];
        let mut response = self
            .client
            .post(&self.token_url)
            .form(&form)
            .send()
            .await
            .map_err(|_| unavailable("no answer"))?;
        let status = response.status();
        if !status.is_success() {
            tracing::warn!(
                status = status.as_u16(),
                "the token endpoint refused the code"
            );
            return Err(if status == reqwest::StatusCode::BAD_REQUEST {
                ExchangeError::Refused
            } else {
                ExchangeError::Unavailable
            });
        }
        let mut body = Vec::new();
        while let Some(chunk) = response
            .chunk()
            .await
            .map_err(|_| unavailable("the answer broke off"))?
        {
            if body.len() + chunk.len() > MAX_ANSWER_BYTES {
                return Err(unavailable("the answer is too large"));
            }
            body.extend_from_slice(&chunk);
        }
        let answer: TokenAnswer =
            serde_json::from_slice(&body).map_err(|_| unavailable("the answer is unreadable"))?;
        Ok(SecretString::from(answer.id_token))
    }
}

/// One log line that names the step, never a value.
fn unavailable(step: &'static str) -> ExchangeError {
    tracing::warn!(step, "the code exchange failed");
    ExchangeError::Unavailable
}

impl CodeExchanger for HttpCodeExchanger {
    fn exchange<'a>(
        &'a self,
        code: &'a SecretString,
        verifier: &'a SecretString,
    ) -> Pin<Box<dyn Future<Output = Result<SecretString, ExchangeError>> + Send + 'a>> {
        Box::pin(self.trade(code, verifier))
    }
}

/// A provider for tests: it answers what the test sets and keeps what it got.
#[cfg(any(test, feature = "test-support"))]
#[allow(
    clippy::unwrap_used,
    reason = "test double: a poisoned lock must stop the test"
)]
pub mod fakes {
    use std::{future::Future, pin::Pin, sync::Mutex};

    use secrecy::{ExposeSecret, SecretString};

    use super::{CodeExchanger, ExchangeError};

    #[derive(Default)]
    pub struct FakeExchanger {
        answers: Mutex<Vec<(String, Result<String, ExchangeError>)>>,
        calls: Mutex<Vec<(String, String)>>,
    }

    impl FakeExchanger {
        /// What the code `code` gives. A code without an answer is refused.
        pub fn set(&self, code: &str, answer: Result<String, ExchangeError>) {
            self.answers.lock().unwrap().push((code.to_owned(), answer));
        }

        /// The `(code, verifier)` of each exchange, in order.
        pub fn calls(&self) -> Vec<(String, String)> {
            self.calls.lock().unwrap().clone()
        }
    }

    impl CodeExchanger for FakeExchanger {
        fn exchange<'a>(
            &'a self,
            code: &'a SecretString,
            verifier: &'a SecretString,
        ) -> Pin<Box<dyn Future<Output = Result<SecretString, ExchangeError>> + Send + 'a>>
        {
            Box::pin(async move {
                let code = code.expose_secret().to_owned();
                let verifier = verifier.expose_secret().to_owned();
                self.calls.lock().unwrap().push((code.clone(), verifier));
                let answers = self.answers.lock().unwrap();
                let found = answers.iter().rev().find(|(known, _)| *known == code);
                match found {
                    Some((_, answer)) => answer.clone().map(SecretString::from),
                    None => Err(ExchangeError::Refused),
                }
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{collections::HashMap, sync::Arc, time::Instant};

    use axum::{
        Form, Router,
        http::{StatusCode, header},
        response::IntoResponse,
        routing::post,
    };
    use secrecy::{ExposeSecret, SecretString};
    use tokio::{net::TcpListener, sync::Mutex};

    use super::{CodeExchanger, ExchangeError, HttpCodeExchanger};

    type Seen = Arc<Mutex<Vec<HashMap<String, String>>>>;

    /// A token endpoint on a free port. The code of the form picks the answer.
    async fn server() -> (HttpCodeExchanger, Seen) {
        let seen = Seen::default();
        let log = Arc::clone(&seen);
        let app = Router::new()
            .route(
                "/token",
                post(
                    move |Form(form): Form<HashMap<String, String>>| async move {
                        let code = form.get("code").cloned().unwrap_or_default();
                        log.lock().await.push(form);
                        match code.as_str() {
                            "ok" => r#"{"id_token":"the-token","expires_in":3599}"#.into_response(),
                            "bad" => StatusCode::BAD_REQUEST.into_response(),
                            "broken" => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
                            "client" => StatusCode::UNAUTHORIZED.into_response(),
                            "moved" => (StatusCode::FOUND, [(header::LOCATION, "/elsewhere")])
                                .into_response(),
                            "html" => "<html>".into_response(),
                            "large" => format!(r#"{{"id_token":"{}"}}"#, "x".repeat(70_000))
                                .into_response(),
                            _ => {
                                std::future::pending::<()>().await;
                                StatusCode::OK.into_response()
                            }
                        }
                    },
                ),
            )
            .route(
                "/elsewhere",
                post(|| async { r#"{"id_token":"followed"}"# }),
            );
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}/token", listener.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        let client = HttpCodeExchanger::new(
            url,
            "client-id".to_owned(),
            SecretString::from("client-secret".to_owned()),
            "http://localhost:5185/login/google/callback".to_owned(),
        )
        .unwrap();
        (client, seen)
    }

    async fn run(client: &HttpCodeExchanger, code: &str) -> Result<String, ExchangeError> {
        let code = SecretString::from(code.to_owned());
        let verifier = SecretString::from("the-verifier".to_owned());
        client
            .exchange(&code, &verifier)
            .await
            .map(|token| token.expose_secret().to_owned())
    }

    #[tokio::test]
    async fn the_exchange_sends_the_code_flow_fields_and_returns_the_id_token() {
        let (client, seen) = server().await;

        assert_eq!(run(&client, "ok").await.unwrap(), "the-token");

        let form = seen.lock().await.pop().unwrap();
        for (key, value) in [
            ("grant_type", "authorization_code"),
            ("code", "ok"),
            ("code_verifier", "the-verifier"),
            ("client_id", "client-id"),
            ("client_secret", "client-secret"),
            (
                "redirect_uri",
                "http://localhost:5185/login/google/callback",
            ),
        ] {
            assert_eq!(form.get(key).map(String::as_str), Some(value), "{key}");
        }
    }

    #[tokio::test]
    async fn only_a_400_is_a_refused_code_and_no_redirect_is_followed() {
        let (client, _) = server().await;

        assert_eq!(run(&client, "bad").await, Err(ExchangeError::Refused));
        for code in ["broken", "client", "moved", "html", "large"] {
            assert_eq!(
                run(&client, code).await,
                Err(ExchangeError::Unavailable),
                "{code}"
            );
        }
    }

    #[tokio::test]
    async fn a_silent_endpoint_ends_after_five_seconds() {
        let (client, _) = server().await;
        let start = Instant::now();

        assert_eq!(
            run(&client, "silent").await,
            Err(ExchangeError::Unavailable)
        );

        let secs = start.elapsed().as_secs();
        assert!((5..8).contains(&secs), "{secs}");
    }

    #[test]
    fn debug_hides_the_client_secret() {
        let client = HttpCodeExchanger::new(
            "https://oauth2.example.test/token".to_owned(),
            "client-id".to_owned(),
            SecretString::from("client-secret".to_owned()),
            "https://portal.example.test/login/google/callback".to_owned(),
        )
        .unwrap();

        assert!(!format!("{client:?}").contains("client-secret"));
    }
}
