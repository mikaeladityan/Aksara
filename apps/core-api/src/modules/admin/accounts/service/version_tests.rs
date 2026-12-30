//! Tests of the `version` of an `Account` (BR24, AB25).

use futures::future::join_all;
use secrecy::SecretString;
use sqlx::PgPool;
use uuid::Uuid;

use super::{ResetPassword, test_support::*};
use crate::{
    modules::admin::{
        accounts::error::AdminAccountsError as E,
        auth::test_support::{enroll, seed_account, seed_session},
    },
    permission::Actor,
};
use platform::test_support::{count_queries, one_connection_pool};

const WHY: &str = "needed for the audit";

/// A Super Admin that acts, and a plain target Account at `version` 1.
async fn actor_and_target(pool: &PgPool) -> (Actor, Uuid) {
    let (actor, _) = super_actor(pool, "root@example.com").await;
    let target = seed_account(pool, "target@example.com", &[], false).await;
    (actor, target.account_id)
}

#[sqlx::test]
async fn a_stale_account_edit_or_move_is_409_and_nothing_changes(pool: PgPool) {
    let svc = service(&pool);
    let (actor, id) = actor_and_target(&pool).await;
    let other = seed_account(&pool, "other@example.com", &[], false).await;
    let first = svc
        .update_account(&actor, (id, 1), Some("Ani"), None)
        .await
        .unwrap();

    let edit = svc
        .update_account(&actor, (id, 1), Some("Budi"), None)
        .await;
    let moved = svc.move_account(&actor, (id, 1), other.role_id, WHY).await;
    let future = svc
        .update_account(&actor, (id, 9), Some("Budi"), None)
        .await;

    assert_eq!(first.version, 2);
    for result in [edit, moved, future] {
        assert!(matches!(result, Err(E::StaleVersion)), "{result:?}");
    }
    let stored = svc.account(id).await.unwrap();
    assert_eq!(stored.name, "Ani");
    assert_eq!(stored.role_id, first.role_id);
    assert_eq!(stored.version, 2);
    assert_eq!(audit_count(&pool, "admin_accounts.account_update").await, 1);
    assert_eq!(audit_count(&pool, "admin_accounts.account_role").await, 0);
}

#[sqlx::test]
async fn ten_parallel_account_moves_at_one_version_one_wins(pool: PgPool) {
    // AB25, T07
    let svc = service(&pool);
    let (actor, id) = actor_and_target(&pool).await;
    let mut roles = Vec::new();
    for n in 0..10 {
        let seed = seed_account(&pool, &format!("p{n}@example.com"), &[], false).await;
        roles.push(seed.role_id);
    }

    let results = join_all(
        roles
            .iter()
            .map(|role| svc.move_account(&actor, (id, 1), *role, WHY)),
    )
    .await;

    let won: Vec<_> = results.iter().filter_map(|r| r.as_ref().ok()).collect();
    assert_eq!(won.len(), 1);
    let stale = results
        .iter()
        .filter(|r| matches!(r, Err(E::StaleVersion)))
        .count();
    assert_eq!(stale, 9);
    let stored = svc.account(id).await.unwrap();
    assert_eq!((stored.role_id, stored.version), (won[0].role_id, 2));
    assert_eq!(audit_count(&pool, "admin_accounts.account_role").await, 1);
}

#[sqlx::test]
async fn an_edit_or_move_that_changes_nothing_keeps_the_version_and_writes_nothing(pool: PgPool) {
    let svc = service(&pool);
    let (actor, id) = actor_and_target(&pool).await;
    let stored = svc.account(id).await.unwrap();

    let edit = svc
        .update_account(
            &actor,
            (id, 1),
            Some(&stored.name),
            Some("TARGET@example.com"),
        )
        .await
        .unwrap();
    let moved = svc
        .move_account(&actor, (id, 1), stored.role_id, WHY)
        .await
        .unwrap();
    let stale = svc
        .update_account(&actor, (id, 2), Some(&stored.name), None)
        .await;

    assert_eq!((edit.version, moved.version), (1, 1));
    assert!(matches!(stale, Err(E::StaleVersion)), "{stale:?}");
    assert_eq!(audit_count(&pool, "admin_accounts.account_update").await, 0);
    assert_eq!(audit_count(&pool, "admin_accounts.account_role").await, 0);
}

#[sqlx::test]
async fn a_status_change_adds_one_and_a_sign_in_action_adds_nothing(pool: PgPool) {
    let svc = service(&pool);
    let (actor, id) = actor_and_target(&pool).await;
    enroll(&pool, id).await;
    seed_session(&pool, id).await;

    let reset = ResetPassword {
        password: SecretString::from("a long temporary password".to_owned()),
        reason: WHY,
        ip: None,
    };
    let kept = [
        svc.unlock_account(&actor, id, WHY).await.unwrap().version,
        svc.reset_password_with(&actor, id, reset)
            .await
            .unwrap()
            .version,
        svc.reset_account_mfa(&actor, id, WHY)
            .await
            .unwrap()
            .version,
        svc.revoke_account_sessions(&actor, id, WHY)
            .await
            .unwrap()
            .version,
    ];
    let suspended = svc.suspend_account(&actor, id, WHY).await.unwrap();
    let active = svc.reactivate_account(&actor, id, WHY).await.unwrap();

    assert_eq!(kept, [1; 4]);
    assert_eq!((suspended.version, active.version), (2, 3));
}

#[sqlx::test]
async fn an_account_edit_runs_a_fixed_number_of_statements(pool: PgPool) {
    // T09
    let one = one_connection_pool(&pool).await;
    let svc = service(&one);
    let (actor, _) = super_actor(&pool, "root@example.com").await;
    let mut counts = Vec::new();
    for (email, sessions) in [
        ("warm@example.com", 0),
        ("one@example.com", 1),
        ("ten@example.com", 10),
    ] {
        let seed = seed_account(&pool, email, &[], false).await;
        for _ in 0..sessions {
            seed_session(&pool, seed.account_id).await;
        }
        let (row, statements) =
            count_queries(svc.update_account(&actor, (seed.account_id, 1), Some("Ani"), None))
                .await;
        assert!(row.is_ok(), "{row:?}");
        counts.push(statements);
    }
    // The first round also prepares the connection.
    assert_eq!(counts[1], counts[2], "{counts:?}");
}
