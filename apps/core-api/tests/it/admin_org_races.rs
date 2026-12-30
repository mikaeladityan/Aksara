//! Races on the Division tree with real parallel transactions (OR1, OR3, AC3, AB4, T07). The held
//! transaction tests stop a request at the lock that it must take, so their result does not depend
//! on timing luck.

#![expect(
    clippy::unwrap_used,
    reason = "test helpers: a failed seed or read must abort the test"
)]

use std::time::Duration;

use axum::{http::StatusCode, response::Response};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::common::{TestApp, body_json};

const ROUNDS: usize = 5;
const LIMIT: Duration = Duration::from_secs(30);
/// Long enough for a request to reach the lock that the held transaction has.
const BLOCKED: Duration = Duration::from_millis(500);
const WHY: &str = "restructure of the team";
/// The advisory lock of every structure write (`ADMIN_STRUCTURE_LOCK_KEY`).
const STRUCTURE_LOCK: i64 = 7_243_051_900_002;

/// The status of a response and the `code` of its error body.
async fn outcome(res: Response) -> (StatusCode, String) {
    let status = res.status();
    let code = body_json(res).await["code"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    (status, code)
}

fn refused(code: &str) -> (StatusCode, String) {
    (StatusCode::CONFLICT, code.to_owned())
}

async fn root(app: &TestApp) -> String {
    app.admin_token("root@example.com", true, &[]).await
}

async fn division(pool: &PgPool, name: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO admin_divisions (id, name) VALUES (gen_random_uuid(), $1) RETURNING id",
    )
    .bind(name)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn hide(app: &TestApp, token: &str, id: Uuid) -> Response {
    app.post_json(
        &format!("/admin/divisions/{id}/hide"),
        Some(token),
        &json!({ "reason": WHY }),
    )
    .await
}

async fn role_count(pool: &PgPool, division: Uuid) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM admin_roles WHERE division_id = $1")
        .bind(division)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn division_of(pool: &PgPool, role: Uuid) -> Uuid {
    sqlx::query_scalar("SELECT division_id FROM admin_roles WHERE id = $1")
        .bind(role)
        .fetch_one(pool)
        .await
        .unwrap()
}

fn account_body(email: &str, role: Uuid) -> Value {
    json!({ "name": "Ani", "email": email, "password": "a long first password", "role_id": role })
}

async fn move_to(app: &TestApp, token: &str, account: Uuid, role: Uuid) -> Response {
    app.post_json(
        &format!("/admin/accounts/{account}/role"),
        Some(token),
        &json!({ "role_id": role, "reason": WHY, "version": 1 }),
    )
    .await
}

/// Runs `request` while another transaction hides `division` and has not committed, then commits.
async fn during_a_hide(
    pool: &PgPool,
    division: Uuid,
    request: impl Future<Output = Response>,
) -> (StatusCode, String) {
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("SELECT pg_advisory_xact_lock($1)")
        .bind(STRUCTURE_LOCK)
        .execute(&mut *tx)
        .await
        .unwrap();
    sqlx::query("UPDATE admin_divisions SET status = 'inactive' WHERE id = $1")
        .bind(division)
        .execute(&mut *tx)
        .await
        .unwrap();
    let commit = async {
        tokio::time::sleep(BLOCKED).await;
        tx.commit().await.unwrap();
    };
    let (res, ()) = tokio::time::timeout(LIMIT, async { tokio::join!(request, commit) })
        .await
        .unwrap();
    outcome(res).await
}

/// The same hide without the structure lock: the Account routes never take it, so only the lock of
/// the Division row can stop them.
async fn during_a_row_hide(
    pool: &PgPool,
    division: Uuid,
    request: impl Future<Output = Response>,
) -> (StatusCode, String) {
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("UPDATE admin_divisions SET status = 'inactive' WHERE id = $1")
        .bind(division)
        .execute(&mut *tx)
        .await
        .unwrap();
    let commit = async {
        tokio::time::sleep(BLOCKED).await;
        tx.commit().await.unwrap();
    };
    let (res, ()) = tokio::time::timeout(LIMIT, async { tokio::join!(request, commit) })
        .await
        .unwrap();
    outcome(res).await
}

#[sqlx::test]
async fn two_parallel_moves_that_form_a_cycle_leave_one(pool: PgPool) {
    // AC3, OR1: each move is valid alone.
    let app = TestApp::new(pool.clone()).await;
    let token = root(&app).await;
    for round in 0..ROUNDS {
        let a = division(&pool, &format!("A{round}")).await;
        let b = division(&pool, &format!("B{round}")).await;
        let go = |id: Uuid, parent: Uuid| {
            let (app, token) = (&app, &token);
            async move {
                let res = app
                    .patch_json(
                        &format!("/admin/divisions/{id}"),
                        Some(token),
                        &json!({ "parent_id": parent, "version": 1 }),
                    )
                    .await;
                outcome(res).await
            }
        };

        let (first, second) =
            tokio::time::timeout(LIMIT, async { tokio::join!(go(a, b), go(b, a)) })
                .await
                .unwrap();

        let mut got = [first, second];
        got.sort();
        assert_eq!(
            got,
            [(StatusCode::OK, String::new()), refused("division_cycle")]
        );
        let parents: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM admin_divisions WHERE id IN ($1, $2) AND parent_id IS NOT NULL",
        )
        .bind(a)
        .bind(b)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(parents, 1);
    }
}

#[sqlx::test]
async fn a_role_create_beside_a_hide_ends_before_it_or_is_refused(pool: PgPool) {
    // AB4, OR3, OR5: a Role does not block a hide, so the create may win first.
    let app = TestApp::new(pool.clone()).await;
    let token = root(&app).await;
    let position: Uuid = sqlx::query_scalar(
        "INSERT INTO admin_positions (id, name, rank) VALUES (gen_random_uuid(), 'Staff', 1) RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    for round in 0..ROUNDS {
        let target = division(&pool, &format!("D{round}")).await;
        let body = json!({ "division_id": target, "position_id": position });

        let (created, hidden) = tokio::time::timeout(LIMIT, async {
            tokio::join!(
                app.post_json("/admin/roles", Some(&token), &body),
                hide(&app, &token, target)
            )
        })
        .await
        .unwrap();

        assert_eq!(hidden.status(), StatusCode::OK);
        let roles = role_count(&pool, target).await;
        match outcome(created).await {
            (StatusCode::CREATED, _) => assert_eq!(roles, 1),
            other => {
                assert_eq!(other, refused("inactive"));
                assert_eq!(roles, 0);
            }
        }
    }
}

#[sqlx::test]
async fn a_role_create_waits_for_a_hide_and_is_refused(pool: PgPool) {
    // AB4: a hidden Division never gets a new Role.
    let app = TestApp::new(pool.clone()).await;
    let token = root(&app).await;
    let role = app.seed_role("Exam", "Proctor").await;
    let position: Uuid = sqlx::query_scalar("SELECT position_id FROM admin_roles WHERE id = $1")
        .bind(role)
        .fetch_one(&pool)
        .await
        .unwrap();
    let target = division(&pool, "Lama").await;
    let body = json!({ "division_id": target, "position_id": position });

    let got = during_a_hide(
        &pool,
        target,
        app.post_json("/admin/roles", Some(&token), &body),
    )
    .await;

    assert_eq!(got, refused("inactive"));
    assert_eq!(role_count(&pool, target).await, 0);
}

#[sqlx::test]
async fn an_account_move_and_a_hide_never_both_succeed(pool: PgPool) {
    // OR3, OR6.
    let app = TestApp::new(pool.clone()).await;
    let token = root(&app).await;
    for round in 0..ROUNDS {
        let account = app
            .seed_admin(&format!("m{round}@example.com"), false, &[])
            .await;
        let role = app.seed_role(&format!("D{round}"), "Staff").await;
        let target = division_of(&pool, role).await;

        let (moved, hidden) = tokio::time::timeout(LIMIT, async {
            tokio::join!(
                move_to(&app, &token, account, role),
                hide(&app, &token, target)
            )
        })
        .await
        .unwrap();

        let got = (outcome(moved).await, outcome(hidden).await);
        let ok = (StatusCode::OK, String::new());
        assert!(
            got == (ok.clone(), refused("has_accounts")) || got == (refused("inactive"), ok),
            "{got:?}"
        );
    }
}

#[sqlx::test]
async fn an_account_move_waits_for_a_hide_of_the_division_and_is_refused(pool: PgPool) {
    // OR3, OR6: the move locks the Division row before it reads the status.
    let app = TestApp::new(pool.clone()).await;
    let token = root(&app).await;
    let account = app.seed_admin("ani@example.com", false, &[]).await;
    let role = app.seed_role("Exam", "Proctor").await;
    let target = division_of(&pool, role).await;

    let got = during_a_row_hide(&pool, target, move_to(&app, &token, account, role)).await;

    assert_eq!(got, refused("inactive"));
    assert_eq!(
        app.count("SELECT count(*) FROM admin_accounts WHERE role_id IN (SELECT r.id FROM admin_roles r JOIN admin_divisions d ON d.id = r.division_id WHERE d.status = 'inactive')")
            .await,
        0
    );
}

#[sqlx::test]
async fn an_account_create_waits_for_a_hide_of_the_division_and_is_refused(pool: PgPool) {
    // OR3, OR6.
    let app = TestApp::new(pool.clone()).await;
    let token = root(&app).await;
    let role = app.seed_role("Exam", "Proctor").await;
    let target = division_of(&pool, role).await;
    let body = account_body("new@example.com", role);

    let got = during_a_row_hide(
        &pool,
        target,
        app.post_json("/admin/accounts", Some(&token), &body),
    )
    .await;

    assert_eq!(got, refused("inactive"));
    assert_eq!(
        app.count("SELECT count(*) FROM admin_accounts WHERE email = 'new@example.com'")
            .await,
        0
    );
}
