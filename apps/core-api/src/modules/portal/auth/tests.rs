//! Service rules that the HTTP tests do not reach: statement counts, races, audit rows, `Debug`.

use std::sync::Arc;

use futures::future::join_all;
use platform::{auth::TokenCodec, rate_limit::fakes::FakeStore, test_support::count_queries};
use secrecy::SecretString;
use sqlx::PgPool;
use uuid::Uuid;

use super::{
    error::PortalAuthError,
    service::{ChangePasswordInput, Client, LoginInput, PortalActor, PortalAuthService, SignedIn},
};
use crate::config::Config;

const PASSWORD: &str = "correct horse battery staple";
const HASH: &str = "$argon2id$v=19$m=19456,t=2,p=1$YxeDzyLedl4/Er4EX9JPUQ$0Tkcf2j7OksHehdhyWfg1IyD3Uaz+IDzdHhhtgZqPaM";

fn service(pool: &PgPool) -> PortalAuthService {
    let tokens = TokenCodec::new(&Config::for_tests().token_key).unwrap();
    let floor = std::time::Duration::ZERO;
    let limiter = Arc::new(FakeStore::default());
    PortalAuthService::new(pool.clone(), limiter, tokens, floor, None)
}

async fn seed(pool: &PgPool) -> Uuid {
    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO portal_accounts (id, email, name, password_hash, password_changed_at)
         VALUES ($1, 'budi@example.test', 'Budi', $2, now())",
    )
    .bind(id)
    .bind(HASH)
    .execute(pool)
    .await
    .unwrap();
    id
}

async fn login(service: &PortalAuthService, password: &str) -> Result<SignedIn, PortalAuthError> {
    service
        .login(LoginInput {
            email: "budi@example.test".to_owned(),
            password: SecretString::from(password.to_owned()),
            client: Client::default(),
        })
        .await
}

async fn count(pool: &PgPool, sql: &'static str) -> i64 {
    sqlx::query_scalar(sql).fetch_one(pool).await.unwrap()
}

#[sqlx::test]
async fn parallel_sign_ins_never_leave_more_than_ten_sessions(pool: PgPool) {
    // BR10, T07
    seed(&pool).await;
    let service = service(&pool);

    let results = join_all((0..15).map(|_| login(&service, PASSWORD))).await;

    assert!(results.iter().all(Result::is_ok));
    let live = "SELECT count(*) FROM portal_sessions WHERE revoked_at IS NULL";
    assert_eq!(count(&pool, live).await, 10);
}

#[sqlx::test]
async fn parallel_wrong_passwords_lose_no_count_and_lock_once(pool: PgPool) {
    // BR8, D12, T07
    seed(&pool).await;
    let service = service(&pool);

    let results = join_all((0..10).map(|_| login(&service, "not the password"))).await;

    assert!(
        results
            .iter()
            .all(|r| matches!(r, Err(PortalAuthError::InvalidCredentials)))
    );
    let locks = "SELECT count(*) FROM audit_logs WHERE action = 'portal_auth.locked'";
    assert_eq!(count(&pool, locks).await, 1);
    let failed = "SELECT count(*) FROM audit_logs WHERE action = 'portal_auth.login_failed'";
    assert_eq!(count(&pool, failed).await, 5);
}

#[sqlx::test]
async fn one_of_ten_parallel_password_changes_wins(pool: PgPool) {
    // D12, T07
    let account = seed(&pool).await;
    let service = service(&pool);
    let actor = PortalActor::new(account, [], false);
    let change = |new: String| {
        service.change_password(
            &actor,
            Uuid::now_v7(),
            ChangePasswordInput {
                current_password: SecretString::from(PASSWORD.to_owned()),
                new_password: SecretString::from(new),
                email: "budi@example.test".to_owned(),
                name: "Budi".to_owned(),
                ip: None,
            },
        )
    };

    let results = join_all((0..10).map(|n| change(format!("long passphrase number {n}")))).await;

    assert_eq!(results.iter().filter(|result| result.is_ok()).count(), 1);
    for loser in results.into_iter().filter_map(Result::err) {
        assert!(
            matches!(loser, PortalAuthError::WrongCurrentPassword),
            "{loser:?}"
        );
    }
    let changes = "SELECT count(*) FROM audit_logs WHERE action = 'portal_auth.password_change'";
    assert_eq!(count(&pool, changes).await, 1);
}

#[sqlx::test]
async fn each_end_of_a_session_writes_one_audit_row(pool: PgPool) {
    // S02
    let account = seed(&pool).await;
    let service = service(&pool);
    let actor = PortalActor::new(account, [], false);
    login(&service, PASSWORD).await.unwrap();
    login(&service, PASSWORD).await.unwrap();
    let ids: Vec<Uuid> = sqlx::query_scalar("SELECT id FROM portal_sessions ORDER BY created_at")
        .fetch_all(&pool)
        .await
        .unwrap();

    service.logout(&actor, ids[0]).await.unwrap();
    service.logout(&actor, ids[0]).await.unwrap();
    service.revoke_session(&actor, ids[1]).await.unwrap();
    let again = service.revoke_session(&actor, ids[1]).await;

    assert!(matches!(again, Err(PortalAuthError::SessionNotFound)));
    let ended = "SELECT count(*) FROM audit_logs
                  WHERE action IN ('portal_auth.logout', 'portal_auth.session_revoke')";
    assert_eq!(count(&pool, ended).await, 2);
}

#[sqlx::test]
async fn the_session_check_and_list_cost_the_same_for_1_and_10_sessions(pool: PgPool) {
    // T09
    let account = seed(&pool).await;
    let service = service(&pool);
    let actor = PortalActor::new(account, [], false);
    let token = login(&service, PASSWORD).await.unwrap().token;
    service.authenticate(&token).await.unwrap(); // warm up
    service.list_sessions(&actor, Uuid::nil()).await.unwrap();

    let (_, check_one) = count_queries(service.authenticate(&token)).await;
    let (_, list_one) = count_queries(service.list_sessions(&actor, Uuid::nil())).await;
    for _ in 0..9 {
        login(&service, PASSWORD).await.unwrap();
    }
    let (_, check_ten) = count_queries(service.authenticate(&token)).await;
    let (list, list_ten) = count_queries(service.list_sessions(&actor, Uuid::nil())).await;

    assert_eq!(list.unwrap().len(), 10);
    assert_eq!((check_one, list_one), (1, 1));
    assert_eq!((check_ten, list_ten), (1, 1));
}

#[sqlx::test]
async fn debug_output_of_a_new_session_hides_the_token(pool: PgPool) {
    // S03
    seed(&pool).await;

    let signed_in = login(&service(&pool), PASSWORD).await.unwrap();

    let printed = format!("{signed_in:?}");
    assert!(!printed.contains(&signed_in.token), "{printed}");
}
