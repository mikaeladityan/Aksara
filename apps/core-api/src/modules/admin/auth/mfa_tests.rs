//! Service tests of the second factor: BR26 to BR33, AB22 to AB26.

use std::{net::IpAddr, sync::Arc};

use futures::future::join_all;
use secrecy::{ExposeSecret, SecretString};
use sqlx::PgPool;
use uuid::Uuid;

use super::{
    error::AdminAuthError,
    model::AccountStatus,
    service::{ChangePasswordInput, LoginInput, LoginOutcome, LoginOutput, VerifyMfaInput},
    test_support::{
        BrokenStore, TEST_PASSWORD, code, enroll, seed_account, seed_session,
        seed_spare_super_admin, service, service_with_sealer, service_with_store, tokens,
    },
};
use crate::{config::Config, permission::Actor};
use platform::auth::{PasswordError, SecretSealer};

const EMAIL: &str = "a@example.com";

fn secret(text: &str) -> SecretString {
    SecretString::from(text.to_owned())
}

fn ip() -> Option<IpAddr> {
    Some(IpAddr::from([203, 0, 113, 1]))
}

async fn password_step(
    svc: &super::service::AdminAuthService,
    password: &str,
) -> Result<LoginOutcome, AdminAuthError> {
    svc.login(LoginInput {
        email: EMAIL.to_owned(),
        password: secret(password),
        ip: ip(),
        user_agent: None,
    })
    .await
}

/// The challenge of a right password.
async fn challenge(svc: &super::service::AdminAuthService) -> String {
    match password_step(svc, TEST_PASSWORD).await.unwrap() {
        LoginOutcome::MfaRequired(challenge) => challenge.token,
        LoginOutcome::SignedIn(_) => panic!("the Account has MFA, so a code must be due"),
    }
}

async fn code_step(
    svc: &super::service::AdminAuthService,
    challenge_token: &str,
    code: &SecretString,
) -> Result<LoginOutput, AdminAuthError> {
    svc.verify_mfa(VerifyMfaInput {
        challenge_token: challenge_token.to_owned(),
        code: code.clone(),
        ip: ip(),
        user_agent: None,
    })
    .await
}

async fn live_sessions(pool: &PgPool, account_id: Uuid) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM admin_sessions WHERE account_id = $1 AND revoked_at IS NULL",
    )
    .bind(account_id)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn failed_count(pool: &PgPool, account_id: Uuid) -> i16 {
    sqlx::query_scalar("SELECT failed_login_count FROM admin_accounts WHERE id = $1")
        .bind(account_id)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn count_action(pool: &PgPool, action: &str) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM audit_logs WHERE action = $1")
        .bind(action)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn key_id(pool: &PgPool, account_id: Uuid) -> String {
    sqlx::query_scalar("SELECT key_id FROM admin_mfa_credentials WHERE account_id = $1")
        .bind(account_id)
        .fetch_one(pool)
        .await
        .unwrap()
}

// ---- sign-in ----

#[sqlx::test]
async fn login_with_mfa_creates_no_session_before_the_code(pool: PgPool) {
    // AB22 / BR27
    let seed = seed_account(&pool, EMAIL, &[], false).await;
    let totp = enroll(&pool, seed.account_id).await;
    let svc = service(&pool);

    let token = challenge(&svc).await;

    assert_eq!(live_sessions(&pool, seed.account_id).await, 0);
    assert_eq!(count_action(&pool, "admin_auth.login").await, 0);
    assert!(
        svc.authenticate(&token).await.is_err(),
        "a challenge is not a session token"
    );

    let session = code_step(&svc, &token, &code(&totp, 0)).await.unwrap();

    assert!(tokens().verify(&session.token).is_ok());
    assert_eq!(live_sessions(&pool, seed.account_id).await, 1);
    let payload: serde_json::Value =
        sqlx::query_scalar("SELECT payload FROM audit_logs WHERE action = 'admin_auth.login'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(payload["factor"], "totp");
}

#[sqlx::test]
async fn one_code_works_once_also_in_two_parallel_requests(pool: PgPool) {
    // AB23 / BR28
    let seed = seed_account(&pool, EMAIL, &[], false).await;
    let totp = enroll(&pool, seed.account_id).await;
    let svc = service(&pool);
    let token = challenge(&svc).await;
    let typed = code(&totp, 0);

    let results = join_all((0..4).map(|_| code_step(&svc, &token, &typed))).await;

    assert_eq!(results.iter().filter(|r| r.is_ok()).count(), 1);
    assert_eq!(live_sessions(&pool, seed.account_id).await, 1);
    // An older step is used up too.
    let older = code_step(&svc, &token, &code(&totp, -1)).await;
    assert!(older.is_err(), "{older:?}");
}

#[sqlx::test]
async fn wrong_codes_count_toward_the_lock_and_a_new_password_login_does_not_reset_them(
    pool: PgPool,
) {
    // AB24 / BR29
    let seed = seed_account(&pool, EMAIL, &[], false).await;
    let totp = enroll(&pool, seed.account_id).await;
    let svc = service(&pool);

    for n in 1..=4 {
        let token = challenge(&svc).await;
        let wrong = code_step(&svc, &token, &secret("not-a-code")).await;
        assert!(
            matches!(wrong, Err(AdminAuthError::InvalidLoginCode)),
            "{wrong:?}"
        );
        assert_eq!(failed_count(&pool, seed.account_id).await, n);
    }
    let token = challenge(&svc).await;
    let fifth = code_step(&svc, &token, &secret("not-a-code")).await;
    let right = code_step(&svc, &token, &code(&totp, 0)).await;

    assert!(
        matches!(fifth, Err(AdminAuthError::AccountLocked { .. })),
        "{fifth:?}"
    );
    assert!(
        matches!(right, Err(AdminAuthError::AccountLocked { .. })),
        "{right:?}"
    );
    assert_eq!(live_sessions(&pool, seed.account_id).await, 0);
    assert_eq!(count_action(&pool, "admin_auth.mfa_failed").await, 5);
    assert_eq!(count_action(&pool, "admin_auth.locked").await, 1);
}

#[sqlx::test]
async fn a_right_code_clears_earlier_failures(pool: PgPool) {
    let seed = seed_account(&pool, EMAIL, &[], false).await;
    let totp = enroll(&pool, seed.account_id).await;
    let svc = service(&pool);
    let token = challenge(&svc).await;
    let _ = code_step(&svc, &token, &secret("000")).await;

    code_step(&svc, &token, &code(&totp, 0)).await.unwrap();

    assert_eq!(failed_count(&pool, seed.account_id).await, 0);
}

#[sqlx::test]
async fn a_challenge_dies_with_a_password_change_a_suspension_or_an_mfa_reset(pool: PgPool) {
    // BR27
    seed_spare_super_admin(&pool).await;
    let changes = [
        "UPDATE admin_accounts SET password_changed_at = now() + interval '1 second' WHERE id = $1",
        "UPDATE admin_accounts SET status = 'suspended' WHERE id = $1",
        "DELETE FROM admin_mfa_credentials WHERE account_id = $1",
    ];
    let seed = seed_account(&pool, EMAIL, &[], false).await;
    let svc = service(&pool);
    for change in changes {
        sqlx::query("DELETE FROM admin_mfa_credentials WHERE account_id = $1")
            .bind(seed.account_id)
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query("UPDATE admin_accounts SET status = $2 WHERE id = $1")
            .bind(seed.account_id)
            .bind(AccountStatus::Active)
            .execute(&pool)
            .await
            .unwrap();
        let totp = enroll(&pool, seed.account_id).await;
        let token = challenge(&svc).await;
        sqlx::query(change)
            .bind(seed.account_id)
            .execute(&pool)
            .await
            .unwrap();

        let result = code_step(&svc, &token, &code(&totp, 0)).await;

        assert!(
            matches!(result, Err(AdminAuthError::ChallengeExpired)),
            "{change}: {result:?}"
        );
    }
    assert_eq!(live_sessions(&pool, seed.account_id).await, 0);
}

#[sqlx::test]
async fn an_old_challenge_and_a_session_token_do_not_open_the_code_step(pool: PgPool) {
    let seed = seed_account(&pool, EMAIL, &[], false).await;
    let totp = enroll(&pool, seed.account_id).await;
    let svc = service(&pool);
    let now = time::OffsetDateTime::now_utc();
    let changed_at: time::OffsetDateTime =
        sqlx::query_scalar("SELECT password_changed_at FROM admin_accounts WHERE id = $1")
            .bind(seed.account_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    let claims = platform::auth::MfaChallengeClaims {
        account_id: seed.account_id,
        password_changed_at: changed_at,
    };
    let minute = time::Duration::minutes(1);
    let old = tokens()
        .issue_mfa_challenge(&claims, now - minute * 6, now - minute)
        .unwrap();
    let session = tokens().issue(Uuid::now_v7(), now, now + minute).unwrap();

    for token in [old.as_str(), session.as_str(), "", "v4.local.x"] {
        let result = code_step(&svc, token, &code(&totp, 0)).await;
        assert!(
            matches!(result, Err(AdminAuthError::ChallengeExpired)),
            "{result:?}"
        );
    }
    assert_eq!(failed_count(&pool, seed.account_id).await, 0);
}

#[sqlx::test]
async fn code_attempts_share_one_ip_limit_apart_from_the_password(pool: PgPool) {
    // BR5 for every route that takes a code (S15).
    let seed = seed_account(&pool, EMAIL, &[], false).await;
    let session = seed_session(&pool, seed.account_id).await;
    let actor = Actor::new(seed.account_id, [], false);
    let svc = service(&pool);
    for _ in 0..18 {
        let _ = code_step(&svc, "x", &secret("000000")).await;
    }
    let confirm = svc
        .confirm_mfa(&actor, session, &secret("000000"), ip())
        .await;
    let renew = svc
        .renew_recovery_codes(&actor, &secret("000000"), ip())
        .await;
    assert!(matches!(confirm, Err(AdminAuthError::MfaNotStarted)));
    assert!(matches!(renew, Err(AdminAuthError::MfaNotStarted)));

    let blocked = [
        code_step(&svc, "x", &secret("000000")).await.map(|_| ()),
        svc.confirm_mfa(&actor, session, &secret("000000"), ip())
            .await
            .map(|_| ()),
        svc.renew_recovery_codes(&actor, &secret("000000"), ip())
            .await
            .map(|_| ()),
    ];

    for result in blocked {
        assert!(
            matches!(result, Err(AdminAuthError::RateLimited { .. })),
            "{result:?}"
        );
    }
    assert!(password_step(&svc, TEST_PASSWORD).await.is_ok());
}

#[sqlx::test]
async fn code_routes_fail_closed_when_the_limit_store_is_down(pool: PgPool) {
    let seed = seed_account(&pool, EMAIL, &[], false).await;
    let actor = Actor::new(seed.account_id, [], false);
    let svc = service_with_store(&pool, Arc::new(BrokenStore));
    let code = secret("000000");

    let results = [
        code_step(&svc, "x", &code).await.map(|_| ()),
        svc.confirm_mfa(&actor, Uuid::now_v7(), &code, ip())
            .await
            .map(|_| ()),
        svc.renew_recovery_codes(&actor, &code, ip())
            .await
            .map(|_| ()),
    ];

    for result in results {
        assert!(
            matches!(result, Err(AdminAuthError::LimitStoreUnavailable)),
            "{result:?}"
        );
    }
}

// ---- enrollment and recovery codes ----

#[sqlx::test]
async fn an_enrollment_starts_works_only_after_its_first_code_and_ends_other_sessions(
    pool: PgPool,
) {
    let seed = seed_account(&pool, EMAIL, &[], false).await;
    let current = seed_session(&pool, seed.account_id).await;
    let stranger = seed_session(&pool, seed.account_id).await;
    let actor = Actor::new(seed.account_id, [], false);
    let svc = service(&pool);

    let too_early = svc
        .confirm_mfa(&actor, current, &secret("000000"), ip())
        .await;
    assert!(matches!(too_early, Err(AdminAuthError::MfaNotStarted)));
    let first = svc.enroll_mfa(&actor, EMAIL).await.unwrap();
    let second = svc.enroll_mfa(&actor, EMAIL).await.unwrap();
    assert_ne!(first.secret.expose_secret(), second.secret.expose_secret());
    // Not confirmed yet: the password alone still opens the enrollment session.
    assert!(matches!(
        password_step(&svc, TEST_PASSWORD).await.unwrap(),
        LoginOutcome::SignedIn(_)
    ));

    let replaced = svc
        .confirm_mfa(&actor, current, &code(&first.secret, 0), ip())
        .await;
    let codes = svc
        .confirm_mfa(&actor, current, &code(&second.secret, 0), ip())
        .await
        .unwrap();

    assert!(
        matches!(replaced, Err(AdminAuthError::InvalidCode)),
        "{replaced:?}"
    );
    assert_eq!(codes.len(), 10);
    let live: Vec<Uuid> =
        sqlx::query_scalar("SELECT id FROM admin_sessions WHERE revoked_at IS NULL")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(live, [current], "{stranger}");
    let again = svc.enroll_mfa(&actor, EMAIL).await;
    assert!(matches!(again, Err(AdminAuthError::MfaAlreadyEnrolled)));
    let confirmed_twice = svc
        .confirm_mfa(&actor, current, &code(&second.secret, 1), ip())
        .await;
    assert!(matches!(
        confirmed_twice,
        Err(AdminAuthError::MfaAlreadyEnrolled)
    ));
}

#[sqlx::test]
async fn a_recovery_code_signs_in_once_and_new_codes_replace_the_old_ones(pool: PgPool) {
    // BR30
    let seed = seed_account(&pool, EMAIL, &[], false).await;
    let session = seed_session(&pool, seed.account_id).await;
    let actor = Actor::new(seed.account_id, [], false);
    let svc = service(&pool);
    let totp = svc.enroll_mfa(&actor, EMAIL).await.unwrap().secret;
    let old = svc
        .confirm_mfa(&actor, session, &code(&totp, -1), ip())
        .await
        .unwrap();
    let token = challenge(&svc).await;

    let first = code_step(&svc, &token, &secret(&old[0].to_lowercase())).await;
    let again = code_step(&svc, &token, &secret(&old[0])).await;

    assert!(first.is_ok(), "{first:?}");
    assert!(
        matches!(again, Err(AdminAuthError::InvalidLoginCode)),
        "{again:?}"
    );
    assert_eq!(
        count_action(&pool, "admin_auth.recovery_code_used").await,
        1
    );

    // A recovery code cannot make new recovery codes; a TOTP code can.
    let by_recovery = svc
        .renew_recovery_codes(&actor, &secret(&old[1]), ip())
        .await;
    assert!(matches!(by_recovery, Err(AdminAuthError::InvalidCode)));
    let new = svc
        .renew_recovery_codes(&actor, &code(&totp, 0), ip())
        .await
        .unwrap();
    let with_old = code_step(&svc, &token, &secret(&old[1])).await;
    let with_new = code_step(&svc, &token, &secret(&new[0])).await;
    assert!(with_old.is_err(), "{with_old:?}");
    assert!(with_new.is_ok(), "{with_new:?}");
}

#[sqlx::test]
async fn wrong_codes_in_a_session_lock_the_account(pool: PgPool) {
    // BR29: a stolen session cannot guess a code either.
    let seed = seed_account(&pool, EMAIL, &[], false).await;
    enroll(&pool, seed.account_id).await;
    let actor = Actor::new(seed.account_id, [], false);
    let svc = service(&pool);
    for _ in 0..4 {
        let wrong = svc.renew_recovery_codes(&actor, &secret("000"), ip()).await;
        assert!(
            matches!(wrong, Err(AdminAuthError::InvalidCode)),
            "{wrong:?}"
        );
    }

    let fifth = svc.renew_recovery_codes(&actor, &secret("000"), ip()).await;

    assert!(
        matches!(fifth, Err(AdminAuthError::AccountLocked { .. })),
        "{fifth:?}"
    );
}

// ---- the stored secret ----

#[sqlx::test]
async fn the_database_holds_no_readable_secret_and_no_code(pool: PgPool) {
    let seed = seed_account(&pool, EMAIL, &[], false).await;
    let session = seed_session(&pool, seed.account_id).await;
    let actor = Actor::new(seed.account_id, [], false);
    let svc = service(&pool);
    let totp = svc.enroll_mfa(&actor, EMAIL).await.unwrap().secret;
    let codes = svc
        .confirm_mfa(&actor, session, &code(&totp, 0), ip())
        .await
        .unwrap();

    let dump: String = sqlx::query_scalar(
        "SELECT concat((SELECT string_agg(m::text, ' ') FROM admin_mfa_credentials m),
                       (SELECT string_agg(r::text, ' ') FROM admin_mfa_recovery_codes r),
                       (SELECT string_agg(l::text, ' ') FROM audit_logs l))",
    )
    .fetch_one(&pool)
    .await
    .unwrap();

    assert!(!dump.contains(totp.expose_secret()));
    for code in &codes {
        assert!(!dump.contains(code.as_str()));
        assert!(!dump.contains(&code.replace('-', "")));
    }
}

#[sqlx::test]
async fn a_secret_copied_to_another_account_does_not_open(pool: PgPool) {
    // AB26 / BR30: an attacker with write access to the table cannot plant a known secret.
    let victim = seed_account(&pool, EMAIL, &[], false).await;
    let attacker = seed_account(&pool, "b@example.com", &[], false).await;
    enroll(&pool, victim.account_id).await;
    let known = enroll(&pool, attacker.account_id).await;
    sqlx::query(
        "UPDATE admin_mfa_credentials v SET secret_encrypted = a.secret_encrypted
           FROM admin_mfa_credentials a WHERE v.account_id = $1 AND a.account_id = $2",
    )
    .bind(victim.account_id)
    .bind(attacker.account_id)
    .execute(&pool)
    .await
    .unwrap();
    let svc = service(&pool);
    let token = challenge(&svc).await;

    let result = code_step(&svc, &token, &code(&known, 0)).await;

    assert!(
        matches!(result, Err(AdminAuthError::Token(_))),
        "{result:?}"
    );
    assert_eq!(live_sessions(&pool, victim.account_id).await, 0);
}

#[sqlx::test]
async fn after_a_key_change_the_next_sign_in_moves_the_secret_to_the_new_key(pool: PgPool) {
    // BR33
    let seed = seed_account(&pool, EMAIL, &[], false).await;
    let totp = enroll(&pool, seed.account_id).await;
    let old_id = key_id(&pool, seed.account_id).await;
    let old_key = Config::for_tests().mfa_key;
    let new_key = secret(&"5a".repeat(32));
    let both =
        SecretSealer::new(("MFA_KEY", &new_key), Some(("MFA_KEY_PREVIOUS", &old_key))).unwrap();
    let only_new = SecretSealer::new(("MFA_KEY", &new_key), None).unwrap();

    // Without the previous key nobody can finish: an error, never a sign-in.
    let early = service_with_sealer(&pool, only_new.clone());
    let token = challenge(&early).await;
    let refused = code_step(&early, &token, &code(&totp, -1)).await;
    assert!(
        matches!(refused, Err(AdminAuthError::Token(_))),
        "{refused:?}"
    );

    code_step(&service_with_sealer(&pool, both), &token, &code(&totp, -1))
        .await
        .unwrap();
    assert_ne!(key_id(&pool, seed.account_id).await, old_id);

    let late = code_step(
        &service_with_sealer(&pool, only_new),
        &token,
        &code(&totp, 0),
    )
    .await;
    assert!(late.is_ok(), "{late:?}");
}

// ---- common passwords ----

#[sqlx::test]
async fn a_common_password_is_refused_on_the_password_change(pool: PgPool) {
    // AB25 / BR32
    let seed = seed_account(&pool, EMAIL, &[], false).await;
    let sid = seed_session(&pool, seed.account_id).await;
    let actor = Actor::new(seed.account_id, [], false);
    let svc = service(&pool);

    for new in ["password1234", "Aksara2026!!", "Test.Admin.99"] {
        let result = svc
            .change_password(
                &actor,
                sid,
                ChangePasswordInput {
                    current_password: secret(TEST_PASSWORD),
                    new_password: secret(new),
                    email: EMAIL.to_owned(),
                    name: "Test Admin".to_owned(),
                    ip: ip(),
                },
            )
            .await;
        assert!(
            matches!(
                result,
                Err(AdminAuthError::Password(PasswordError::TooCommon))
            ),
            "{new}: {result:?}"
        );
    }
    assert!(password_step(&svc, TEST_PASSWORD).await.is_ok());
}
