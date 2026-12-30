use pasetors::{
    Local,
    claims::{Claims, ClaimsValidationRules},
    keys::SymmetricKey,
    local,
    token::UntrustedToken,
    version4::V4,
};
use secrecy::SecretString;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

use super::TokenCodec;
use crate::error::AppError;

/// 32 bytes as 64 hex characters (N2 of the plan).
const KEY_A: &str = "00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff";
const KEY_B: &str = "ffeeddccbbaa99887766554433221100ffeeddccbbaa99887766554433221100";

fn codec_with(key: &str) -> TokenCodec {
    TokenCodec::new(&SecretString::from(key.to_owned())).unwrap()
}

fn codec() -> TokenCodec {
    codec_with(KEY_A)
}

/// The same key as `KEY_A`, for tests that build a token by hand.
fn raw_key(hex: &str) -> SymmetricKey<V4> {
    let bytes: Vec<u8> = (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(hex.get(i..i + 2).unwrap(), 16).unwrap())
        .collect();
    SymmetricKey::<V4>::from(&bytes).unwrap()
}

fn in_one_hour() -> OffsetDateTime {
    OffsetDateTime::now_utc() + Duration::hours(1)
}

#[test]
fn token_round_trip_returns_the_session_id_and_expiry() {
    let sid = Uuid::now_v7();
    let now = OffsetDateTime::now_utc();
    let expires_at = in_one_hour();

    let token = codec().issue(sid, now, expires_at).unwrap();
    let claims = codec().verify(&token).unwrap();

    assert_eq!(claims.sid, sid);
    assert_eq!(
        claims.expires_at.unix_timestamp(),
        expires_at.unix_timestamp()
    );
}

#[test]
fn token_is_a_v4_local_token() {
    let token = codec()
        .issue(Uuid::now_v7(), OffsetDateTime::now_utc(), in_one_hour())
        .unwrap();

    assert!(token.starts_with("v4.local."));
}

#[test]
fn token_payload_holds_only_sid_iat_and_exp() {
    let token = codec()
        .issue(Uuid::now_v7(), OffsetDateTime::now_utc(), in_one_hour())
        .unwrap();

    let untrusted = UntrustedToken::<Local, V4>::try_from(token.as_str()).unwrap();
    let mut rules = ClaimsValidationRules::new();
    rules.disable_valid_at();
    let trusted = local::decrypt(
        &raw_key(KEY_A),
        &untrusted,
        &rules,
        None,
        Some(b"aksara:admin"),
    )
    .unwrap();
    let mut names: Vec<String> = trusted
        .payload_claims()
        .unwrap()
        .to_string()
        .map(|json| {
            serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(&json)
                .unwrap()
                .keys()
                .cloned()
                .collect()
        })
        .unwrap();
    names.sort();

    assert_eq!(names, ["exp", "iat", "sid"]);
}

#[test]
fn token_for_another_audience_is_rejected() {
    let mut claims = Claims::new().unwrap();
    claims
        .add_additional("sid", Uuid::now_v7().to_string())
        .unwrap();
    let token = local::encrypt(&raw_key(KEY_A), &claims, None, Some(b"aksara:main")).unwrap();

    assert!(matches!(
        codec().verify(&token),
        Err(AppError::Unauthorized)
    ));
}

#[test]
fn token_from_another_key_is_rejected() {
    let token = codec_with(KEY_B)
        .issue(Uuid::now_v7(), OffsetDateTime::now_utc(), in_one_hour())
        .unwrap();

    assert!(matches!(
        codec().verify(&token),
        Err(AppError::Unauthorized)
    ));
}

#[test]
fn expired_token_is_rejected() {
    let now = OffsetDateTime::now_utc();
    let token = codec()
        .issue(
            Uuid::now_v7(),
            now - Duration::hours(2),
            now - Duration::hours(1),
        )
        .unwrap();

    assert!(matches!(
        codec().verify(&token),
        Err(AppError::Unauthorized)
    ));
}

#[test]
fn tampered_token_is_rejected() {
    let token = codec()
        .issue(Uuid::now_v7(), OffsetDateTime::now_utc(), in_one_hour())
        .unwrap();
    let mut bytes = token.into_bytes();
    let last = bytes.len() - 2;
    bytes[last] = if bytes[last] == b'A' { b'B' } else { b'A' };
    let tampered = String::from_utf8(bytes).unwrap();

    assert!(matches!(
        codec().verify(&tampered),
        Err(AppError::Unauthorized)
    ));
}

#[test]
fn garbage_is_rejected() {
    for input in ["", "anything", "v4.local.", "v4.public.abc", "v4.local.!!!"] {
        assert!(
            matches!(codec().verify(input), Err(AppError::Unauthorized)),
            "{input}"
        );
    }
}

#[test]
fn key_must_be_64_hex_characters() {
    for bad in [
        "",
        "test-only-key",
        KEY_A.get(..62).unwrap(),
        &format!("{KEY_A}00"),
        &KEY_A.replace('0', "g"),
    ] {
        let error = TokenCodec::new(&SecretString::from(bad.to_owned()))
            .err()
            .unwrap();
        assert!(
            !error.to_string().contains(bad) || bad.is_empty(),
            "the key leaked: {bad}"
        );
    }
}
