use std::{net::SocketAddr, time::Duration};

use anyhow::Context;
use axum::http::HeaderValue;
use platform::{
    auth::SecretSealer,
    client_ip::BffGroup,
    config::{bff_secret, ensure_distinct_secrets, non_empty, optional, required},
    mail::SmtpMailer,
    redact::redacted_debug,
};
use secrecy::{ExposeSecret, SecretString};
use url::Url;

/// Mailpit, the local mail server of a debug build (Local setup).
const DEV_SMTP_URL: &str = "smtp://127.0.0.1:1025";
/// The real Google (ADR 0021).
pub const GOOGLE_ISSUER: &str = "https://accounts.google.com";
const DEV_MAIL_FROM: &str = "Aksara <no-reply@aksara.test>";
/// A registration and a reset answer no sooner than this, so a known address is not told apart by
/// its time (AB2).
const MIN_MAIL_ANSWER: Duration = Duration::from_millis(300);

/// The OAuth client of Google (ADR 0021). Only the API holds the secret.
#[derive(Clone)]
pub struct GoogleClient {
    pub client_id: String,
    pub client_secret: SecretString,
    /// Where Google lives (plan N2). Always the real one in a release build.
    pub issuer: String,
}

redacted_debug!(GoogleClient);

/// The settings of the Portal that depend on the kind of build.
#[derive(Debug, Clone)]
struct PortalSettings {
    origin: String,
    google: Option<GoogleClient>,
    smtp_url: SecretString,
    mail_from: String,
}

#[derive(Debug, Clone)]
pub struct Config {
    /// Holds the database password. `SecretString` keeps it out of `Debug` output (S03).
    pub database_url: SecretString,
    pub listen_addr: SocketAddr,
    pub db_max_connections: u32,
    /// Empty = same-origin deployment, no CORS headers.
    pub cors_origins: Vec<HeaderValue>,
    /// Key of the PASETO access token: 64 hex characters (32 bytes). `TokenCodec::new` checks it.
    pub token_key: SecretString,
    /// Key that encrypts the TOTP secrets of Internal Admins: 64 hex characters (ADR 0014). A new
    /// value makes every stored secret unreadable, so back it up.
    pub mfa_key: SecretString,
    /// The key before the last change. Set it only while stored secrets still name it (BR33).
    pub mfa_key_previous: Option<SecretString>,
    /// Shared secret of the admin BFF. The API trusts `X-Client-IP` only with it (S04). At least
    /// 32 characters.
    pub admin_bff_secret: SecretString,
    /// Shared secret of the Portal BFF, like `admin_bff_secret` for `/portal/*` (S04).
    pub portal_bff_secret: SecretString,
    /// Origin of the Portal web app, without a trailing slash. Every mail link starts with it.
    pub portal_origin: String,
    /// `None` only in a debug build: Google sign-in is then off.
    pub google: Option<GoogleClient>,
    /// The mail server. It can hold a login, so it is a secret.
    pub smtp_url: SecretString,
    /// The sender of every mail, for example `Aksara <no-reply@example.com>`.
    pub mail_from: String,
    /// The shortest answer time of a public mail request (AB2). Fixed; a test shortens it.
    pub min_mail_answer: Duration,
    /// Queue Redis. Must use maxmemory-policy noeviction (J08).
    pub redis_url: SecretString,
    /// True on exactly one worker instance: it runs the cron schedules (J09).
    pub worker_run_schedules: bool,
}

/// `/admin/*`: the BFF group of `apps/admin-web`.
pub struct AdminBff;

impl BffGroup for AdminBff {
    type Config = Config;

    fn secret(config: &Config) -> &SecretString {
        &config.admin_bff_secret
    }
}

/// `/portal/*`: the BFF group of `apps/portal-web`.
pub struct PortalBff;

impl BffGroup for PortalBff {
    type Config = Config;

    fn secret(config: &Config) -> &SecretString {
        &config.portal_bff_secret
    }
}

/// Reads the Portal settings. A release build needs the Google client and the mail server; a
/// debug build sends to Mailpit and can leave Google off (ADR 0021).
fn portal_settings(
    release: bool,
    origin: &str,
    get: impl Fn(&str) -> Option<String>,
) -> anyhow::Result<PortalSettings> {
    let needed = |name: &str, fallback: &str| match get(name) {
        Some(value) => Ok(value),
        None if release => Err(anyhow::anyhow!("{name} is not set")),
        None => Ok(fallback.to_owned()),
    };
    let google = match (get("GOOGLE_CLIENT_ID"), get("GOOGLE_CLIENT_SECRET")) {
        (Some(client_id), Some(secret)) => Some(GoogleClient {
            client_id,
            client_secret: SecretString::from(secret),
            issuer: google_issuer(release, get("GOOGLE_ISSUER"))?,
        }),
        (None, None) if !release => None,
        (id, _) => {
            let name = if id.is_none() {
                "GOOGLE_CLIENT_ID"
            } else {
                "GOOGLE_CLIENT_SECRET"
            };
            anyhow::bail!("{name} is not set");
        }
    };
    let smtp_url = SecretString::from(needed("SMTP_URL", DEV_SMTP_URL)?);
    let mail_from = needed("MAIL_FROM", DEV_MAIL_FROM)?;
    SmtpMailer::new(&smtp_url, &mail_from)?; // opens no connection: it checks both values at startup
    anyhow::ensure!(
        !release || is_encrypted(&smtp_url),
        "SMTP_URL must use smtps:// or smtp://...?tls=required"
    );
    let origin = bare_origin("PORTAL_ORIGIN", origin)?;
    anyhow::ensure!(
        !release || origin.starts_with("https://"),
        "PORTAL_ORIGIN must use https://"
    );
    Ok(PortalSettings {
        origin,
        google,
        smtp_url,
        mail_from,
    })
}

/// A mail holds a link with a token, so a server connection must not fall back to plain text.
fn is_encrypted(smtp_url: &SecretString) -> bool {
    Url::parse(smtp_url.expose_secret()).is_ok_and(|url| {
        let tls: Vec<_> = url.query_pairs().filter(|(key, _)| key == "tls").collect();
        url.scheme() == "smtps"
            || (!tls.is_empty() && tls.iter().all(|(_, value)| value == "required"))
    })
}

/// The real Google, or in a debug build the address of a fake one.
fn google_issuer(release: bool, raw: Option<String>) -> anyhow::Result<String> {
    let issuer = match raw {
        Some(value) => bare_origin("GOOGLE_ISSUER", &value)?,
        None => GOOGLE_ISSUER.to_owned(),
    };
    anyhow::ensure!(
        !release || issuer == GOOGLE_ISSUER,
        "GOOGLE_ISSUER must be {GOOGLE_ISSUER} in a release build"
    );
    Ok(issuer)
}

/// `scheme://host[:port]`, without a path, a query, or a login. `name` is the variable.
fn bare_origin(name: &str, raw: &str) -> anyhow::Result<String> {
    let url = Url::parse(raw).with_context(|| format!("{name} is not an address"))?;
    let bare = matches!(url.scheme(), "http" | "https")
        && url.path() == "/"
        && url.query().is_none()
        && url.fragment().is_none()
        && url.username().is_empty()
        && url.password().is_none();
    anyhow::ensure!(bare, "{name} must look like https://portal.example.com");
    Ok(url.origin().ascii_serialization())
}

impl Config {
    /// The sealer of the TOTP secrets (ADR 0014).
    pub fn mfa_sealer(&self) -> anyhow::Result<SecretSealer> {
        let previous = self.mfa_key_previous.as_ref();
        SecretSealer::new(
            ("MFA_KEY", &self.mfa_key),
            previous.map(|key| ("MFA_KEY_PREVIOUS", key)),
        )
    }

    pub fn from_env() -> anyhow::Result<Self> {
        let token_key = required("TOKEN_KEY")?;
        let mfa_key = required("MFA_KEY")?;
        let admin_bff_secret = bff_secret("ADMIN_BFF_SECRET", required("ADMIN_BFF_SECRET")?)?;
        let portal_bff_secret = bff_secret("PORTAL_BFF_SECRET", required("PORTAL_BFF_SECRET")?)?;
        let portal = portal_settings(
            !cfg!(debug_assertions),
            &required("PORTAL_ORIGIN")?,
            non_empty,
        )?;
        let mfa_key_previous = non_empty("MFA_KEY_PREVIOUS");
        let mut secrets = vec![
            ("TOKEN_KEY", token_key.as_str()),
            ("MFA_KEY", &mfa_key),
            ("ADMIN_BFF_SECRET", admin_bff_secret.expose_secret()),
            ("PORTAL_BFF_SECRET", portal_bff_secret.expose_secret()),
        ];
        if let Some(previous) = &mfa_key_previous {
            secrets.push(("MFA_KEY_PREVIOUS", previous));
        }
        ensure_distinct_secrets(&secrets)?;
        Ok(Self {
            database_url: SecretString::from(required("DATABASE_URL")?),
            listen_addr: optional("LISTEN_ADDR", "0.0.0.0:3100")
                .parse()
                .context("LISTEN_ADDR is not a socket address")?,
            db_max_connections: optional("DB_MAX_CONNECTIONS", "10")
                .parse()
                .context("DB_MAX_CONNECTIONS is not a number")?,
            cors_origins: optional("CORS_ORIGINS", "")
                .split(',')
                .filter(|origin| !origin.is_empty())
                .map(|origin| HeaderValue::from_str(origin.trim()))
                .collect::<Result<_, _>>()
                .context("CORS_ORIGINS contains an invalid origin")?,
            token_key: SecretString::from(token_key),
            mfa_key: SecretString::from(mfa_key),
            mfa_key_previous: mfa_key_previous.map(SecretString::from),
            admin_bff_secret,
            portal_bff_secret,
            portal_origin: portal.origin,
            google: portal.google,
            smtp_url: portal.smtp_url,
            mail_from: portal.mail_from,
            min_mail_answer: MIN_MAIL_ANSWER,
            redis_url: SecretString::from(required("REDIS_URL")?),
            worker_run_schedules: optional("WORKER_RUN_SCHEDULES", "false")
                .parse()
                .context("WORKER_RUN_SCHEDULES must be true or false")?,
        })
    }

    /// Fixed configuration for integration tests. The secrets are test-only values.
    pub fn for_tests() -> Self {
        // Load `.env` so the test Redis index applies. A missing file is fine (G06).
        let _ = dotenvy::dotenv();
        Self {
            database_url: SecretString::from(String::new()),
            listen_addr: SocketAddr::from(([127, 0, 0, 1], 0)),
            db_max_connections: 1,
            cors_origins: Vec::new(),
            token_key: SecretString::from(
                "00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff".to_owned(),
            ),
            mfa_key: SecretString::from(
                "ffeeddccbbaa99887766554433221100ffeeddccbbaa99887766554433221100".to_owned(),
            ),
            mfa_key_previous: None,
            admin_bff_secret: SecretString::from(
                "test-only-bff-secret-not-for-production-0000".to_owned(),
            ),
            portal_bff_secret: SecretString::from(
                "test-only-portal-bff-secret-not-for-production".to_owned(),
            ),
            portal_origin: "http://localhost:5185".to_owned(),
            google: Some(GoogleClient {
                client_id: "test-only-client-id".to_owned(),
                client_secret: SecretString::from("test-only-google-secret".to_owned()),
                issuer: GOOGLE_ISSUER.to_owned(),
            }),
            smtp_url: SecretString::from(DEV_SMTP_URL.to_owned()),
            mail_from: DEV_MAIL_FROM.to_owned(),
            min_mail_answer: Duration::from_millis(5),
            // Never the development index (8): tests use their own.
            redis_url: SecretString::from(
                std::env::var("REDIS_TEST_URL")
                    .unwrap_or_else(|_| "redis://127.0.0.1:6379/9".to_owned()),
            ),
            worker_run_schedules: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use platform::{auth::TokenCodec, config::bff_secret};
    use secrecy::{ExposeSecret, SecretString};

    use super::{Config, PortalSettings, portal_settings};

    #[test]
    fn test_config_has_a_valid_token_key_and_bff_secret() {
        let config = Config::for_tests();
        let secret = config.admin_bff_secret.expose_secret().to_owned();

        assert!(TokenCodec::new(&config.token_key).is_ok());
        assert!(bff_secret("ADMIN_BFF_SECRET", secret).is_ok());
    }

    #[test]
    fn debug_output_hides_the_bff_secret() {
        let debug = format!("{:?}", Config::for_tests());

        assert!(!debug.contains("test-only-bff-secret"));
    }

    #[test]
    fn debug_output_hides_connection_url_passwords() {
        let mut config = Config::for_tests();
        config.database_url = SecretString::from("postgres://app:db-pass@db/app".to_owned());
        config.redis_url = SecretString::from("redis://:redis-pass@redis/1".to_owned());

        let debug = format!("{config:?}");

        assert!(!debug.contains("db-pass"), "{debug}");
        assert!(!debug.contains("redis-pass"), "{debug}");
    }

    /// The Portal settings from a list, as `Config::from_env` reads them from the environment.
    fn portal(release: bool, env: &[(&str, &str)]) -> anyhow::Result<PortalSettings> {
        let get = |name: &str| {
            env.iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| (*value).to_owned())
        };
        portal_settings(release, &get("PORTAL_ORIGIN").unwrap_or_default(), get)
    }

    const FULL: [(&str, &str); 5] = [
        ("GOOGLE_CLIENT_ID", "client-id"),
        ("GOOGLE_CLIENT_SECRET", "client-secret-value"),
        (
            "SMTP_URL",
            "smtp://user:smtp-pass@mail.example.test:587?tls=required",
        ),
        ("MAIL_FROM", "Aksara <no-reply@example.test>"),
        ("PORTAL_ORIGIN", "https://portal.example.test/"),
    ];

    #[test]
    fn a_debug_build_needs_neither_google_nor_smtp() {
        let settings = portal(false, &[("PORTAL_ORIGIN", "http://localhost:5185")]).unwrap();

        assert!(settings.google.is_none());
        assert_eq!(settings.origin, "http://localhost:5185");
        assert_eq!(settings.smtp_url.expose_secret(), "smtp://127.0.0.1:1025");
        assert!(!settings.mail_from.is_empty());
    }

    #[test]
    fn a_release_build_refuses_each_missing_google_and_smtp_setting() {
        assert!(portal(true, &FULL).is_ok());

        for missing in [
            "GOOGLE_CLIENT_ID",
            "GOOGLE_CLIENT_SECRET",
            "SMTP_URL",
            "MAIL_FROM",
        ] {
            let env: Vec<_> = FULL
                .iter()
                .copied()
                .filter(|(k, _)| *k != missing)
                .collect();
            let error = portal(true, &env).unwrap_err().to_string();
            assert!(error.contains(missing), "{missing}: {error}");
        }
    }

    #[test]
    fn a_release_build_sends_mail_only_over_tls() {
        // A mail holds a reset link with its token.
        let with =
            |url: &'static str| FULL.map(|(k, v)| if k == "SMTP_URL" { (k, url) } else { (k, v) });

        assert!(portal(true, &with("smtps://mail.example.test")).is_ok());
        for plain in [
            "smtp://mail.example.test:25",
            "smtp://mail.example.test:587?tls=opportunistic",
        ] {
            let error = portal(true, &with(plain)).unwrap_err().to_string();
            assert!(error.contains("SMTP_URL"), "{plain}: {error}");
            assert!(portal(false, &with(plain)).is_ok(), "{plain}");
        }
        let twice = "smtp://mail.example.test:587?tls=required&tls=opportunistic";
        assert!(portal(true, &with(twice)).is_err());
    }

    #[test]
    fn a_release_build_needs_an_https_portal_origin() {
        // A link over http sends its token in plain text.
        let plain = FULL.map(|(k, v)| {
            if k == "PORTAL_ORIGIN" {
                (k, "http://portal.example.test")
            } else {
                (k, v)
            }
        });

        let error = portal(true, &plain).unwrap_err().to_string();

        assert!(error.contains("PORTAL_ORIGIN"), "{error}");
        assert!(portal(false, &plain).is_ok());
    }

    #[test]
    fn only_a_debug_build_may_point_at_another_google() {
        // Plan N2: the fake Google of the UAT.
        let with = |issuer: &'static str| {
            let mut env = FULL.to_vec();
            env.push(("GOOGLE_ISSUER", issuer));
            env
        };
        let issuer_of = |settings: PortalSettings| settings.google.unwrap().issuer;

        assert_eq!(
            issuer_of(portal(true, &FULL).unwrap()),
            "https://accounts.google.com"
        );
        let real = with("https://accounts.google.com");
        assert!(portal(true, &real).is_ok());
        let fake = with("http://localhost:4444");
        let error = portal(true, &fake).unwrap_err().to_string();
        assert!(error.contains("GOOGLE_ISSUER"), "{error}");
        assert_eq!(
            issuer_of(portal(false, &fake).unwrap()),
            "http://localhost:4444"
        );
        assert!(portal(false, &with("localhost:4444")).is_err());
    }

    #[test]
    fn half_a_google_client_is_an_error_in_every_build() {
        let env = [
            ("PORTAL_ORIGIN", "http://localhost:5185"),
            ("GOOGLE_CLIENT_ID", "client-id"),
        ];

        assert!(portal(false, &env).is_err());
    }

    #[test]
    fn the_portal_origin_is_a_bare_http_origin() {
        // AB10: every mail link starts with this value.
        let ok = portal(false, &[("PORTAL_ORIGIN", "https://portal.example.test/")]).unwrap();
        assert_eq!(ok.origin, "https://portal.example.test");

        for bad in [
            "",
            "portal.example.test",
            "ftp://portal.example.test",
            "https://portal.example.test/app",
            "https://portal.example.test/?a=1",
            "https://user@portal.example.test",
        ] {
            assert!(portal(false, &[("PORTAL_ORIGIN", bad)]).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_bad_mail_setting_is_refused_without_its_value() {
        let env = [
            ("PORTAL_ORIGIN", "http://localhost:5185"),
            ("SMTP_URL", "smtp://user:smtp-pass@[bad"),
        ];

        let error = portal(false, &env).unwrap_err();

        assert!(!format!("{error:?}").contains("smtp-pass"));
    }

    #[test]
    fn test_config_has_the_portal_secrets_and_debug_hides_them() {
        let config = Config::for_tests();
        let secret = config.portal_bff_secret.expose_secret().to_owned();
        assert!(bff_secret("PORTAL_BFF_SECRET", secret.clone()).is_ok());
        assert_ne!(secret, config.admin_bff_secret.expose_secret());

        let settings = portal(true, &FULL).unwrap();
        let printed = format!("{config:?} {:?}", settings.google);

        for hidden in [secret.as_str(), "client-secret-value"] {
            assert!(!printed.contains(hidden), "{printed}");
        }
    }
}
