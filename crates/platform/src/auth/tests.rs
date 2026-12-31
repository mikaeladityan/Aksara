use pasetors::{
    Local,
    claims::{Claims, ClaimsValidationRules},
    keys::SymmetricKey,
    local,
    token::UntrustedToken,
    version4::V4,
};
use secrecy::{ExposeSecret, SecretString};
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

use super::{GoogleFlowClaims, GoogleLinkClaims, TokenCodec};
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

/// S20, AB7: each Portal token kind opens only with its own verify, and no other kind does.
#[test]
fn portal_token_kinds_do_not_open_each_other() {
    let codec = codec();
    let (now, until) = (OffsetDateTime::now_utc(), in_one_hour());
    let id = Uuid::now_v7();
    let flow = GoogleFlowClaims {
        state: "state".to_owned(),
        nonce: "nonce".to_owned(),
        verifier: SecretString::from("verifier".to_owned()),
    };
    let link = GoogleLinkClaims {
        account_id: id,
        password_changed_at: now,
        subject: "google-sub".to_owned(),
    };
    let tokens = [
        codec.issue(id, now, until).unwrap(),
        codec.issue_portal_session(id, now, until).unwrap(),
        codec.issue_registration_link(id, now, until).unwrap(),
        codec.issue_reset_link(id, now, until).unwrap(),
        codec.issue_google_flow(&flow, now, until).unwrap(),
        codec.issue_google_link(&link, now, until).unwrap(),
    ];

    for (kind, token) in tokens.iter().enumerate() {
        let opens = [
            codec.verify(token).is_ok(),
            codec.verify_portal_session(token).is_ok(),
            codec.verify_registration_link(token).is_ok(),
            codec.verify_reset_link(token).is_ok(),
            codec.verify_google_flow(token).is_ok(),
            codec.verify_google_link(token).is_ok(),
        ];
        for (verifier, opened) in opens.into_iter().enumerate() {
            assert_eq!(opened, verifier == kind, "token {kind}, verify {verifier}");
        }
    }
}

#[test]
fn portal_tokens_return_what_they_seal() {
    let codec = codec();
    let (now, until) = (OffsetDateTime::now_utc(), in_one_hour());
    let id = Uuid::now_v7();
    let session = codec.issue_portal_session(id, now, until).unwrap();
    let registration = codec.issue_registration_link(id, now, until).unwrap();
    let reset = codec.issue_reset_link(id, now, until).unwrap();
    let flow = GoogleFlowClaims {
        state: "st".to_owned(),
        nonce: "no".to_owned(),
        verifier: SecretString::from("ve".to_owned()),
    };
    let link = GoogleLinkClaims {
        account_id: id,
        password_changed_at: now,
        subject: "google-sub".to_owned(),
    };

    assert_eq!(codec.verify_portal_session(&session).unwrap().sid, id);
    assert_eq!(codec.verify_registration_link(&registration).unwrap(), id);
    assert_eq!(codec.verify_reset_link(&reset).unwrap(), id);
    let opened = codec
        .verify_google_flow(&codec.issue_google_flow(&flow, now, until).unwrap())
        .unwrap();
    assert_eq!((opened.state.as_str(), opened.nonce.as_str()), ("st", "no"));
    assert_eq!(opened.verifier.expose_secret(), "ve");
    let opened = codec
        .verify_google_link(&codec.issue_google_link(&link, now, until).unwrap())
        .unwrap();
    assert_eq!(opened.account_id, id);
    assert_eq!(opened.subject, "google-sub");
    assert_eq!(
        opened.password_changed_at.unix_timestamp_nanos(),
        now.unix_timestamp_nanos()
    );
}

#[test]
fn an_expired_link_token_is_rejected_and_debug_hides_the_claims() {
    let codec = codec();
    let now = OffsetDateTime::now_utc();
    let expired = codec
        .issue_reset_link(
            Uuid::now_v7(),
            now - Duration::hours(2),
            now - Duration::hours(1),
        )
        .unwrap();
    let flow = GoogleFlowClaims {
        state: "secret-state".to_owned(),
        nonce: "secret-nonce".to_owned(),
        verifier: SecretString::from("secret-verifier".to_owned()),
    };
    let link = GoogleLinkClaims {
        account_id: Uuid::now_v7(),
        password_changed_at: now,
        subject: "secret-sub".to_owned(),
    };

    assert!(matches!(
        codec.verify_reset_link(&expired),
        Err(AppError::Unauthorized)
    ));
    let printed = format!("{flow:?} {link:?}");
    assert!(!printed.contains("secret-"), "{printed}");
}
