//! Reading the environment: the parts every app shares. Each app keeps its own `Config`.

use std::str::FromStr;

use anyhow::Context;
use secrecy::SecretString;
use tracing_subscriber::EnvFilter;

/// Log line format. `json` in production, so the log platform can index fields such as
/// `request_id`; `pretty` for a terminal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogFormat {
    Pretty,
    Json,
}

impl FromStr for LogFormat {
    type Err = anyhow::Error;

    fn from_str(value: &str) -> anyhow::Result<Self> {
        match value {
            "pretty" => Ok(Self::Pretty),
            "json" => Ok(Self::Json),
            other => anyhow::bail!("LOG_FORMAT must be pretty or json, got {other:?}"),
        }
    }
}

impl LogFormat {
    /// Reads `LOG_FORMAT` (default `pretty`). Read before `Config::from_env`, so a config error
    /// is already logged in the chosen format.
    pub fn from_env() -> anyhow::Result<Self> {
        optional("LOG_FORMAT", "pretty").parse()
    }
}

/// Logs the place of a panic and never its message: the message can quote user data, and the default hook
/// prints it to stderr (S03).
pub fn install_panic_hook() {
    std::panic::set_hook(Box::new(|info| {
        let place = info.location().map(ToString::to_string).unwrap_or_default();
        tracing::error!(place, "panic");
    }));
}

/// Installs the panic hook and the global tracing subscriber. `RUST_LOG` sets the filter; without it, `info`.
pub fn init_tracing(format: LogFormat) {
    install_panic_hook();
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    let builder = tracing_subscriber::fmt().with_env_filter(filter);
    match format {
        LogFormat::Pretty => builder.init(),
        LogFormat::Json => builder
            .json()
            .flatten_event(true)
            .with_current_span(true)
            .init(),
    }
}

/// One leaked value must not open two trusts, for example the token and the client IP (S04). The
/// error names the keys, never a value.
pub fn ensure_distinct_secrets(secrets: &[(&str, &str)]) -> anyhow::Result<()> {
    for (index, (name, value)) in secrets.iter().enumerate() {
        for (other, other_value) in secrets.iter().skip(index + 1) {
            anyhow::ensure!(
                value != other_value,
                "{name} and {other} must be different values"
            );
        }
    }
    Ok(())
}

/// A BFF secret must be long enough to resist guessing. The error never carries the value.
pub fn bff_secret(name: &str, raw: String) -> anyhow::Result<SecretString> {
    anyhow::ensure!(
        raw.len() >= 32,
        "{name} must have at least 32 characters; make one with `openssl rand -hex 32`"
    );
    Ok(SecretString::from(raw))
}

pub fn required(name: &str) -> anyhow::Result<String> {
    std::env::var(name).with_context(|| format!("{name} is not set"))
}

/// A key that is unset or empty counts as absent (`.env.example` lists the mail keys empty).
pub fn non_empty(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|value| !value.is_empty())
}

pub fn optional(name: &str, default: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| default.to_owned())
}

#[cfg(test)]
mod tests {
    use super::{LogFormat, bff_secret, ensure_distinct_secrets};

    #[test]
    fn log_format_parses_known_values() {
        assert_eq!("json".parse::<LogFormat>().unwrap(), LogFormat::Json);
        assert_eq!("pretty".parse::<LogFormat>().unwrap(), LogFormat::Pretty);
    }

    #[test]
    fn log_format_rejects_unknown_values() {
        assert!("JSON".parse::<LogFormat>().is_err());
        assert!("yaml".parse::<LogFormat>().is_err());
        assert!("".parse::<LogFormat>().is_err());
    }

    #[test]
    fn bff_secret_needs_at_least_32_characters() {
        assert!(bff_secret("PORTAL_BFF_SECRET", "a".repeat(31)).is_err());
        assert!(bff_secret("PORTAL_BFF_SECRET", String::new()).is_err());
        assert!(bff_secret("PORTAL_BFF_SECRET", "a".repeat(32)).is_ok());
    }

    #[test]
    fn bff_secret_error_does_not_carry_the_value() {
        let error = bff_secret("PORTAL_BFF_SECRET", "short-secret".to_owned())
            .err()
            .unwrap();

        assert!(!error.to_string().contains("short-secret"));
    }

    #[test]
    fn secrets_must_be_pairwise_distinct() {
        let (a, b, c) = ("a".repeat(64), "b".repeat(64), "c".repeat(64));

        assert!(ensure_distinct_secrets(&[("A", &a), ("B", &b), ("C", &c)]).is_ok());
        for (x, y, z) in [(&a, &a, &b), (&a, &b, &a), (&b, &a, &a)] {
            let error = ensure_distinct_secrets(&[("A", x), ("B", y), ("C", z)]).unwrap_err();
            assert!(
                !error.to_string().contains(a.as_str()),
                "the error must not carry the value"
            );
        }
    }
}
