use std::net::SocketAddr;

use anyhow::Context;
use axum::http::HeaderValue;
use platform::{
    auth::SecretSealer,
    client_ip::BffGroup,
    config::{bff_secret, ensure_distinct_secrets, non_empty, optional, required},
};
use secrecy::{ExposeSecret, SecretString};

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
        let mfa_key_previous = non_empty("MFA_KEY_PREVIOUS");
        let mut secrets = vec![
            ("TOKEN_KEY", token_key.as_str()),
            ("MFA_KEY", &mfa_key),
            ("ADMIN_BFF_SECRET", admin_bff_secret.expose_secret()),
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

    use super::Config;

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
}
