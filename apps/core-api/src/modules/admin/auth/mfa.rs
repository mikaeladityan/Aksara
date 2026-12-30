//! TOTP codes and recovery codes (BR28, BR30). Pure: no database, no clock.

use platform::auth::{TokenError, random_bytes};
use secrecy::{ExposeSecret, SecretString};
use sha2::{Digest, Sha256};
use totp_rs::{Builder, Secret, Totp};

/// Name that the authenticator app shows.
const ISSUER: &str = "Aksara";
/// Codes of the previous and the next 30 s step are accepted, for a clock that is a little off.
const SKEW_STEPS: u16 = 1;
const RECOVERY_CODES: usize = 10;
/// A recovery code is 80 random bits: 16 base32 characters.
const RECOVERY_BYTES: usize = 10;
const RECOVERY_CHARS: usize = 16;
const TOTP_DIGITS: usize = 6;

#[derive(Debug, thiserror::Error)]
pub(super) enum MfaError {
    /// The stored secret is not a TOTP secret, or the link could not be built. Names no value.
    #[error("the TOTP secret is not usable")]
    Secret,
    #[error(transparent)]
    Random(#[from] TokenError),
}

/// What the user typed, by its shape.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum TypedCode {
    Totp(String),
    /// The SHA-256 of a normalized recovery code.
    Recovery(Vec<u8>),
}

/// One recovery code. The text is shown once; only the hash is stored.
pub(super) struct RecoveryCode {
    pub text: String,
    pub hash: Vec<u8>,
}

/// A new secret of 160 random bits, in base32.
pub(super) fn new_secret() -> Result<SecretString, MfaError> {
    let bytes = random_bytes::<20>()?;
    Ok(SecretString::from(Secret::from(bytes).to_base32()))
}

fn totp(secret: &SecretString, account: &str) -> Result<Totp, MfaError> {
    let secret = Secret::try_from_base32(secret.expose_secret()).map_err(|_| MfaError::Secret)?;
    Builder::new()
        .with_secret(secret)
        .with_skew(SKEW_STEPS)
        .with_issuer(Some(ISSUER))
        // `:` separates the issuer and the account in the link.
        .with_account_name(account.replace(':', "_"))
        .build()
        .map_err(|_| MfaError::Secret)
}

/// The `otpauth://` link that the QR code shows.
pub(super) fn otpauth_uri(secret: &SecretString, email: &str) -> Result<String, MfaError> {
    totp(secret, email)?.to_url().map_err(|_| MfaError::Secret)
}

/// The 30 s step whose code equals `code` at `unix_time`, or `None`. The caller must accept each
/// step once (BR28).
pub(super) fn matching_step(
    secret: &SecretString,
    code: &str,
    unix_time: i64,
) -> Result<Option<i64>, MfaError> {
    let time = u64::try_from(unix_time).map_err(|_| MfaError::Secret)?;
    let step = totp(secret, "")?.check(code, time);
    Ok(step.and_then(|step| i64::try_from(step).ok()))
}

/// Reads a typed code. Spaces and dashes do not count. `None` for any other shape.
pub(super) fn parse_code(typed: &str) -> Option<TypedCode> {
    let code: String = typed
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '-')
        .collect();
    if code.len() == TOTP_DIGITS && code.bytes().all(|b| b.is_ascii_digit()) {
        return Some(TypedCode::Totp(code));
    }
    if code.len() == RECOVERY_CHARS && code.is_ascii() {
        return Some(TypedCode::Recovery(recovery_hash(&code)));
    }
    None
}

/// A fast hash is enough: the code holds 80 random bits.
fn recovery_hash(code: &str) -> Vec<u8> {
    Sha256::digest(code.to_ascii_uppercase().as_bytes()).to_vec()
}

/// Ten new codes, each shown as `ABCD-EFGH-IJKL-MNOP`.
pub(super) fn new_recovery_codes() -> Result<Vec<RecoveryCode>, MfaError> {
    (0..RECOVERY_CODES)
        .map(|_| {
            let raw = Secret::from(random_bytes::<RECOVERY_BYTES>()?.to_vec()).to_base32();
            let hash = recovery_hash(&raw);
            let groups: Vec<String> = raw
                .as_bytes()
                .chunks(4)
                .map(|group| String::from_utf8_lossy(group).into_owned())
                .collect();
            Ok(RecoveryCode {
                text: groups.join("-"),
                hash,
            })
        })
        .collect()
}

/// The current code of a base32 secret, for tests of the sign-in.
#[cfg(test)]
pub(super) fn code_at(secret: &SecretString, unix_time: i64) -> String {
    let time = u64::try_from(unix_time).unwrap();
    totp(secret, "").unwrap().generate(time).to_string()
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use secrecy::{ExposeSecret, SecretString};

    use super::{
        TypedCode, code_at, matching_step, new_recovery_codes, new_secret, otpauth_uri, parse_code,
    };

    /// The SHA-1 secret of RFC 6238 appendix B: ASCII "12345678901234567890".
    fn rfc_secret() -> SecretString {
        SecretString::from("GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ".to_owned())
    }

    #[test]
    fn codes_match_the_rfc_6238_vectors() {
        // Appendix B prints 8 digits; a 6-digit code is their last 6.
        for (time, code) in [
            (59, "287082"),
            (1_111_111_109, "081804"),
            (1_111_111_111, "050471"),
            (1_234_567_890, "005924"),
            (2_000_000_000, "279037"),
        ] {
            assert_eq!(code_at(&rfc_secret(), time), code, "{time}");
            assert_eq!(
                matching_step(&rfc_secret(), code, time).unwrap(),
                Some(time / 30)
            );
        }
    }

    #[test]
    fn a_code_of_the_previous_or_next_step_is_accepted_and_two_steps_away_is_not() {
        let now = 1_234_567_890;
        let at = |offset: i64| code_at(&rfc_secret(), now + offset);
        let step = |code: &str| matching_step(&rfc_secret(), code, now).unwrap();

        assert_eq!(step(&at(-30)), Some(now / 30 - 1));
        assert_eq!(step(&at(30)), Some(now / 30 + 1));
        assert_eq!(step(&at(-60)), None);
        assert_eq!(step(&at(60)), None);
    }

    #[test]
    fn the_link_names_the_issuer_and_the_account() {
        let uri = otpauth_uri(&rfc_secret(), "budi@example.com").unwrap();

        assert!(uri.starts_with("otpauth://totp/Aksara:budi"), "{uri}");
        assert!(
            uri.contains("secret=GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ"),
            "{uri}"
        );
        assert!(uri.contains("issuer=Aksara"), "{uri}");
        // A strange stored email must not block the enrollment.
        assert!(otpauth_uri(&rfc_secret(), "a:b@example.com").is_ok());
    }

    #[test]
    fn a_new_secret_has_160_bits() {
        let secret = new_secret().unwrap();

        assert_eq!(secret.expose_secret().len(), 32);
        assert_ne!(
            secret.expose_secret(),
            new_secret().unwrap().expose_secret()
        );
    }

    #[test]
    fn ten_different_recovery_codes_parse_in_any_case_and_with_or_without_dashes() {
        let codes = new_recovery_codes().unwrap();
        let texts: HashSet<&str> = codes.iter().map(|code| code.text.as_str()).collect();
        assert_eq!(texts.len(), 10);

        for code in &codes {
            assert_eq!(code.text.len(), 19, "{}", code.text);
            for typed in [
                code.text.clone(),
                code.text.to_lowercase(),
                code.text.replace('-', ""),
                format!(" {} ", code.text.replace('-', " ")),
            ] {
                assert_eq!(
                    parse_code(&typed),
                    Some(TypedCode::Recovery(code.hash.clone())),
                    "{typed}"
                );
            }
        }
    }

    #[test]
    fn only_the_two_shapes_are_codes() {
        assert_eq!(
            parse_code("123 456"),
            Some(TypedCode::Totp("123456".to_owned()))
        );
        for typed in [
            "",
            "12345",
            "1234567",
            "12345a",
            "ABCD-EFGH",
            "１２３４５６",
        ] {
            assert_eq!(parse_code(typed), None, "{typed}");
        }
    }
}
