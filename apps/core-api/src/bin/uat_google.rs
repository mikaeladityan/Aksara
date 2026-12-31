//! A local server that plays Google for the UAT run (plan N2). It serves the authorization page
//! with fixed test identities and the token endpoint. It is no route of the API and never ships: the
//! release job does not build this binary (S24).
//!
//! Usage: `env UAT=1 GOOGLE_ISSUER=http://127.0.0.1:<port> GOOGLE_CLIENT_ID=… GOOGLE_CLIENT_SECRET=…
//! bun run --cwd apps/core-api uat-google`, with the same three Google values as the API under test.

use std::{
    collections::HashMap,
    net::{Ipv4Addr, SocketAddr},
    sync::{Arc, Mutex},
};

use anyhow::Context;
use axum::{
    Json, Router,
    extract::{RawQuery, State},
    http::{StatusCode, header},
    response::{Html, IntoResponse, Response},
    routing::{get, post},
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use platform::auth::random_bytes;
use secrecy::{ExposeSecret, SecretString};
use serde_json::json;
use sha2::{Digest, Sha256};
use time::OffsetDateTime;
use url::{Url, form_urlencoded};

const AUTHORIZATION_PATH: &str = "/o/oauth2/v2/auth";
/// The query parameter of this server that names the chosen identity.
const IDENTITY: &str = "uat_identity";

struct TestIdentity {
    key: &'static str,
    label: &'static str,
    subject: &'static str,
    email: &'static str,
    email_verified: bool,
    /// The Workspace domain: with it Google owns the address (BR17).
    hd: Option<&'static str>,
}

const IDENTITIES: [TestIdentity; 5] = [
    TestIdentity {
        key: "verified",
        label: "Akun terverifikasi",
        subject: "uat-sub-1",
        email: "uat.google@example.test",
        email_verified: true,
        hd: Some("example.test"),
    },
    TestIdentity {
        key: "unverified",
        label: "Email belum terverifikasi",
        subject: "uat-sub-2",
        email: "uat.unverified@example.test",
        email_verified: false,
        hd: Some("example.test"),
    },
    TestIdentity {
        key: "second",
        label: "Akun kedua dengan email yang sama",
        subject: "uat-sub-3",
        email: "uat.google@example.test",
        email_verified: true,
        hd: Some("example.test"),
    },
    TestIdentity {
        key: "changed",
        label: "Akun terverifikasi dengan email baru",
        subject: "uat-sub-1",
        email: "uat.changed@example.test",
        email_verified: true,
        hd: Some("example.test"),
    },
    TestIdentity {
        key: "outsider",
        label: "Alamat yang bukan milik Google",
        subject: "uat-sub-4",
        email: "uat.outsider@example.test",
        email_verified: true,
        hd: None,
    },
];

struct Settings {
    address: SocketAddr,
    issuer: String,
    client_id: String,
    client_secret: SecretString,
}

/// What one code stands for, until it is traded.
struct Grant {
    identity: &'static TestIdentity,
    nonce: String,
    challenge: String,
    redirect_uri: String,
}

struct Provider {
    settings: Settings,
    codes: Mutex<HashMap<String, Grant>>,
}

/// Refuses to start outside a UAT run. The port comes from `GOOGLE_ISSUER`, which the API reads too,
/// and must name the loopback address.
fn settings(get: impl Fn(&str) -> Option<String>) -> anyhow::Result<Settings> {
    anyhow::ensure!(get("UAT").as_deref() == Some("1"), "UAT=1 is not set");
    let needed = |name: &str| get(name).with_context(|| format!("{name} is not set"));
    let issuer = needed("GOOGLE_ISSUER")?;
    let port = Url::parse(&issuer)
        .ok()
        .filter(|url| url.scheme() == "http" && url.host_str() == Some("127.0.0.1"))
        .and_then(|url| url.port())
        .context("GOOGLE_ISSUER must look like http://127.0.0.1:<port>")?;
    Ok(Settings {
        address: SocketAddr::from((Ipv4Addr::LOCALHOST, port)),
        issuer: issuer.trim_end_matches('/').to_owned(),
        client_id: needed("GOOGLE_CLIENT_ID")?,
        client_secret: SecretString::from(needed("GOOGLE_CLIENT_SECRET")?),
    })
}

fn router(settings: Settings) -> Router {
    let provider = Arc::new(Provider {
        settings,
        codes: Mutex::default(),
    });
    Router::new()
        .route(AUTHORIZATION_PATH, get(authorize))
        .route("/token", post(token))
        .with_state(provider)
}

fn fields(encoded: &str) -> HashMap<String, String> {
    form_urlencoded::parse(encoded.as_bytes())
        .into_owned()
        .collect()
}

/// The address the flow returns to. Only a loopback one, so this server redirects nowhere else.
fn callback(raw: &str) -> Option<Url> {
    Url::parse(raw).ok().filter(|url| {
        matches!(url.scheme(), "http" | "https")
            && matches!(url.host_str(), Some("localhost" | "127.0.0.1"))
    })
}

/// Without `uat_identity`: the page of the test identities. With it: a code and the way back.
async fn authorize(State(provider): State<Arc<Provider>>, RawQuery(query): RawQuery) -> Response {
    let query = query.unwrap_or_default();
    let params = fields(&query);
    let value = |name: &str| params.get(name).map(String::as_str).unwrap_or_default();
    let asks_for_a_code = value("client_id") == provider.settings.client_id
        && value("response_type") == "code"
        && value("code_challenge_method") == "S256"
        && !value("code_challenge").is_empty()
        && !value("state").is_empty();
    let Some(back) = callback(value("redirect_uri")).filter(|_| asks_for_a_code) else {
        return (StatusCode::BAD_REQUEST, "not an authorization request").into_response();
    };
    let Some(chosen) = params.get(IDENTITY) else {
        return page(&query, back, value("state")).into_response();
    };
    let Some(identity) = IDENTITIES.iter().find(|identity| identity.key == chosen) else {
        return (StatusCode::BAD_REQUEST, "unknown identity").into_response();
    };
    let Ok(random) = random_bytes::<32>() else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };
    let code = URL_SAFE_NO_PAD.encode(random);
    let grant = Grant {
        identity,
        nonce: value("nonce").to_owned(),
        challenge: value("code_challenge").to_owned(),
        redirect_uri: value("redirect_uri").to_owned(),
    };
    let Ok(mut codes) = provider.codes.lock() else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };
    codes.insert(code.clone(), grant);
    let mut back = back;
    back.query_pairs_mut()
        .append_pair("code", &code)
        .append_pair("state", value("state"));
    (
        StatusCode::SEE_OTHER,
        [(header::LOCATION, String::from(back))],
    )
        .into_response()
}

/// One link per identity, and one that cancels. Each address is percent-encoded, so only `&` needs
/// an escape in the page.
fn page(query: &str, mut cancel: Url, state: &str) -> Html<String> {
    cancel
        .query_pairs_mut()
        .append_pair("error", "access_denied")
        .append_pair("state", state);
    let query = form_urlencoded::Serializer::new(String::new())
        .extend_pairs(form_urlencoded::parse(query.as_bytes()))
        .finish();
    let item = |href: &str, label: &str| {
        let href = href.replace('&', "&amp;");
        format!("<li><a href=\"{href}\">{label}</a></li>")
    };
    let mut items: String = IDENTITIES
        .iter()
        .map(|identity| {
            let href = format!("{AUTHORIZATION_PATH}?{query}&{IDENTITY}={}", identity.key);
            item(&href, identity.label)
        })
        .collect();
    items.push_str(&item(cancel.as_str(), "Batal"));
    Html(format!(
        "<!doctype html><html lang=\"id\"><head><meta charset=\"utf-8\"><title>Google (UAT)</title>\
         </head><body><h1>Google (UAT)</h1><ul>{items}</ul></body></html>"
    ))
}

/// Trades a code once, with the checks that Google makes: the client secret, the redirect address,
/// and the PKCE verifier. The ID token has no real signature, as the API checks none (ADR 0021).
async fn token(State(provider): State<Arc<Provider>>, body: String) -> Response {
    let form = fields(&body);
    let value = |name: &str| form.get(name).map(String::as_str).unwrap_or_default();
    let settings = &provider.settings;
    if value("client_id") != settings.client_id
        || value("client_secret") != settings.client_secret.expose_secret()
    {
        return refused(StatusCode::UNAUTHORIZED, "invalid_client");
    }
    let Ok(mut codes) = provider.codes.lock() else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(value("code_verifier")));
    let grant = codes.remove(value("code")).filter(|grant| {
        value("grant_type") == "authorization_code"
            && value("redirect_uri") == grant.redirect_uri
            && challenge == grant.challenge
    });
    let Some(grant) = grant else {
        return refused(StatusCode::BAD_REQUEST, "invalid_grant");
    };
    let mut claims = json!({
        "iss": settings.issuer,
        "aud": settings.client_id,
        "exp": OffsetDateTime::now_utc().unix_timestamp() + 300,
        "nonce": grant.nonce,
        "sub": grant.identity.subject,
        "email": grant.identity.email,
        "email_verified": grant.identity.email_verified,
        "name": "Uji Google",
    });
    if let (Some(hd), Some(claims)) = (grant.identity.hd, claims.as_object_mut()) {
        claims.insert("hd".to_owned(), json!(hd));
    }
    let part = |value: serde_json::Value| URL_SAFE_NO_PAD.encode(value.to_string());
    let id_token = format!("{}.{}.uat", part(json!({ "alg": "none" })), part(claims));
    Json(json!({
        "access_token": "uat",
        "token_type": "Bearer",
        "expires_in": 300,
        "id_token": id_token,
    }))
    .into_response()
}

fn refused(status: StatusCode, error: &str) -> Response {
    (status, Json(json!({ "error": error }))).into_response()
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt().init();

    // No `.env` load: the UAT run names its values itself.
    let settings = settings(|name| std::env::var(name).ok())?;
    let listener = tokio::net::TcpListener::bind(settings.address).await?;
    tracing::info!(address = %settings.address, "fake Google for UAT is listening");
    axum::serve(listener, router(settings)).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::net::Ipv4Addr;

    use axum::{
        Router,
        body::Body,
        http::{Request, StatusCode, header},
    };
    use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
    use platform::oidc::{CodeExchanger, ExchangeError, HttpCodeExchanger};
    use secrecy::{ExposeSecret, SecretString};
    use serde_json::Value;
    use sha2::{Digest, Sha256};
    use tokio::net::TcpListener;
    use tower::ServiceExt;
    use url::Url;

    use super::{Settings, router, settings};

    const ISSUER: &str = "http://127.0.0.1:3199";
    const CALLBACK: &str = "http://localhost:5185/login/google/callback";
    const VERIFIER: &str = "a-verifier-of-at-least-43-characters-0123456789";

    fn env(pairs: &'static [(&str, &str)]) -> anyhow::Result<Settings> {
        settings(|name| {
            pairs
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| (*value).to_owned())
        })
    }

    fn valid() -> Settings {
        env(&[
            ("UAT", "1"),
            ("GOOGLE_ISSUER", ISSUER),
            ("GOOGLE_CLIENT_ID", "uat-client"),
            ("GOOGLE_CLIENT_SECRET", "uat-secret"),
        ])
        .unwrap()
    }

    #[test]
    fn it_starts_only_for_a_uat_run_on_the_loopback_address() {
        // S24
        let base = [
            ("GOOGLE_CLIENT_ID", "uat-client"),
            ("GOOGLE_CLIENT_SECRET", "uat-secret"),
        ];
        let refused: [&'static [(&str, &str)]; 6] = [
            &[("GOOGLE_ISSUER", ISSUER)],
            &[("UAT", "0"), ("GOOGLE_ISSUER", ISSUER)],
            &[("UAT", "1")],
            &[
                ("UAT", "1"),
                ("GOOGLE_ISSUER", "https://accounts.google.com"),
            ],
            &[("UAT", "1"), ("GOOGLE_ISSUER", "http://0.0.0.0:3199")],
            &[("UAT", "1"), ("GOOGLE_ISSUER", "http://192.168.1.5:3199")],
        ];
        for case in refused {
            let all: Vec<_> = case.iter().chain(&base).copied().collect();
            let found = settings(|name| {
                all.iter()
                    .find(|(key, _)| *key == name)
                    .map(|(_, value)| (*value).to_owned())
            });
            assert!(found.is_err(), "{case:?}");
        }

        let good = valid();
        assert_eq!(good.address.ip(), Ipv4Addr::LOCALHOST);
        assert_eq!(good.address.port(), 3199);
    }

    fn challenge() -> String {
        URL_SAFE_NO_PAD.encode(Sha256::digest(VERIFIER))
    }

    fn authorization_path(redirect_uri: &str) -> String {
        let query = url::form_urlencoded::Serializer::new(String::new())
            .append_pair("client_id", "uat-client")
            .append_pair("redirect_uri", redirect_uri)
            .append_pair("response_type", "code")
            .append_pair("scope", "openid email profile")
            .append_pair("state", "the-state")
            .append_pair("nonce", "the-nonce")
            .append_pair("code_challenge", &challenge())
            .append_pair("code_challenge_method", "S256")
            .finish();
        format!("/o/oauth2/v2/auth?{query}")
    }

    async fn get(app: &Router, path: &str) -> (StatusCode, Option<Url>, String) {
        let request = Request::get(path).body(Body::empty()).unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        let status = response.status();
        let location = response
            .headers()
            .get(header::LOCATION)
            .map(|value| Url::parse(value.to_str().unwrap()).unwrap());
        let body = axum::body::to_bytes(response.into_body(), 64 * 1024)
            .await
            .unwrap();
        (status, location, String::from_utf8(body.to_vec()).unwrap())
    }

    /// The `href` of the link whose text is `label`.
    fn link(page: &str, label: &str) -> String {
        let (before, _) = page
            .split_once(&format!("\">{label}</a>"))
            .unwrap_or_else(|| panic!("no link {label} in {page}"));
        let (_, href) = before.rsplit_once("href=\"").unwrap();
        href.replace("&amp;", "&")
    }

    fn param(url: &Url, name: &str) -> Option<String> {
        url.query_pairs()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.into_owned())
    }

    /// Picks an identity on the page and returns the code of the redirect.
    async fn code_of(app: &Router, label: &str) -> String {
        let (_, _, page) = get(app, &authorization_path(CALLBACK)).await;
        let (status, location, _) = get(app, &link(&page, label)).await;
        assert_eq!(status, StatusCode::SEE_OTHER);
        let location = location.unwrap();
        assert!(location.as_str().starts_with(CALLBACK), "{location}");
        assert_eq!(param(&location, "state").as_deref(), Some("the-state"));
        param(&location, "code").unwrap()
    }

    /// The provider on a free port, with the exchanger that the API uses.
    async fn served(secret: &str) -> (Router, HttpCodeExchanger) {
        let app = router(valid());
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let token_url = format!("http://{}/token", listener.local_addr().unwrap());
        let server = app.clone();
        tokio::spawn(async move { axum::serve(listener, server).await.unwrap() });
        let exchanger = HttpCodeExchanger::new(
            token_url,
            "uat-client".to_owned(),
            SecretString::from(secret.to_owned()),
            CALLBACK.to_owned(),
        )
        .unwrap();
        (app, exchanger)
    }

    async fn trade(
        exchanger: &HttpCodeExchanger,
        code: &str,
        verifier: &str,
    ) -> Result<Value, ExchangeError> {
        let code = SecretString::from(code.to_owned());
        let verifier = SecretString::from(verifier.to_owned());
        let token = exchanger.exchange(&code, &verifier).await?;
        let payload = token.expose_secret().split('.').nth(1).unwrap().to_owned();
        Ok(serde_json::from_slice(&URL_SAFE_NO_PAD.decode(payload).unwrap()).unwrap())
    }

    #[tokio::test]
    async fn each_test_identity_gives_its_claims() {
        let (app, exchanger) = served("uat-secret").await;
        let mut seen = Vec::new();
        for label in [VERIFIED, UNVERIFIED, SECOND, CHANGED, OUTSIDER] {
            let code = code_of(&app, label).await;
            let claims = trade(&exchanger, &code, VERIFIER).await.unwrap();
            assert_eq!(claims["iss"], ISSUER);
            assert_eq!(claims["aud"], "uat-client");
            assert_eq!(claims["nonce"], "the-nonce");
            assert!(claims["exp"].as_i64().unwrap() > 1_700_000_000);
            seen.push(claims);
        }
        let [verified, unverified, second, changed, outsider] = &seen[..] else {
            panic!("five identities");
        };

        assert_eq!(verified["email_verified"], true);
        assert_eq!(unverified["email_verified"], false);
        assert_eq!(second["email_verified"], true);
        assert_eq!(verified["email"], second["email"]);
        assert_ne!(verified["sub"], second["sub"]);
        assert_ne!(verified["email"], unverified["email"]);
        // AC15: the same `sub` with another email.
        assert_eq!(changed["sub"], verified["sub"]);
        assert_ne!(changed["email"], verified["email"]);
        // BR17: Google owns a Workspace address.
        for claims in [verified, second, changed] {
            assert_eq!(claims["hd"], "example.test");
        }
        // AC27: a new, verified address that is neither Gmail nor Workspace.
        assert_eq!(outsider["email_verified"], true);
        assert!(outsider.get("hd").is_none());
        let email = outsider["email"].as_str().unwrap();
        assert!(!email.ends_with("@gmail.com"));
        for claims in [verified, unverified, second, changed] {
            assert_ne!(outsider["sub"], claims["sub"]);
            assert_ne!(outsider["email"], claims["email"]);
        }
    }

    const VERIFIED: &str = "Akun terverifikasi";
    const UNVERIFIED: &str = "Email belum terverifikasi";
    const SECOND: &str = "Akun kedua dengan email yang sama";
    const CHANGED: &str = "Akun terverifikasi dengan email baru";
    const OUTSIDER: &str = "Alamat yang bukan milik Google";

    #[tokio::test]
    async fn the_cancel_link_returns_an_error_and_the_state() {
        let app = router(valid());

        let (_, _, page) = get(&app, &authorization_path(CALLBACK)).await;
        let cancel = Url::parse(&link(&page, "Batal")).unwrap();

        assert!(cancel.as_str().starts_with(CALLBACK), "{cancel}");
        assert_eq!(param(&cancel, "error").as_deref(), Some("access_denied"));
        assert_eq!(param(&cancel, "state").as_deref(), Some("the-state"));
    }

    #[tokio::test]
    async fn a_wrong_verifier_or_secret_or_a_used_code_gives_no_token() {
        let (app, exchanger) = served("uat-secret").await;
        let code = code_of(&app, VERIFIED).await;
        let other = "another-verifier-of-at-least-43-characters-012";

        assert_eq!(
            trade(&exchanger, &code, other).await,
            Err(ExchangeError::Refused)
        );
        let code = code_of(&app, VERIFIED).await;
        trade(&exchanger, &code, VERIFIER).await.unwrap();
        assert_eq!(
            trade(&exchanger, &code, VERIFIER).await,
            Err(ExchangeError::Refused)
        );
        let (app, wrong_secret) = served("not-the-secret").await;
        let code = code_of(&app, VERIFIED).await;
        // Google answers 401 for a bad client.
        assert_eq!(
            trade(&wrong_secret, &code, VERIFIER).await,
            Err(ExchangeError::Unavailable)
        );
    }

    #[tokio::test]
    async fn a_request_that_google_would_refuse_shows_no_page() {
        let app = router(valid());
        let good = authorization_path(CALLBACK);

        for path in [
            authorization_path("https://attacker.example/login/google/callback"),
            good.replace("client_id=uat-client", "client_id=other"),
            good.replace("code_challenge_method=S256", "code_challenge_method=plain"),
            good.replace("response_type=code", "response_type=token"),
        ] {
            let (status, location, page) = get(&app, &path).await;

            assert_eq!(status, StatusCode::BAD_REQUEST, "{path}");
            assert!(location.is_none() && !page.contains("href="), "{path}");
        }
    }
}
