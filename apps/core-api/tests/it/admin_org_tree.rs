//! `GET /admin/organization` of docs/modules/admin-organization/api.md through the real router
//! (AC1). The statement count is a service test (AB5).

#![expect(
    clippy::unwrap_used,
    reason = "test helpers: a failed seed or read must abort the test"
)]

use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::common::{ADMIN_PASSWORD_HASH, TestApp, body_json};

const URI: &str = "/admin/organization";

async fn tree(app: &TestApp, token: &str) -> Vec<Value> {
    let res = app.get(URI, Some(token)).await;
    assert_eq!(res.status(), StatusCode::OK);
    body_json(res).await["divisions"]
        .as_array()
        .unwrap()
        .clone()
}

async fn post(app: &TestApp, token: &str, uri: &str, body: Value) -> Uuid {
    let res = app.post_json(uri, Some(token), &body).await;
    assert_eq!(res.status(), StatusCode::CREATED, "{body}");
    body_json(res).await["id"]
        .as_str()
        .unwrap()
        .parse()
        .unwrap()
}

fn names(list: &[Value]) -> Vec<&str> {
    list.iter().map(|d| d["name"].as_str().unwrap()).collect()
}

#[sqlx::test]
async fn a_new_chart_shows_the_divisions_and_a_role_without_a_key(pool: PgPool) {
    // AC1.
    let app = TestApp::new(pool).await;
    let token = app.admin_token("root@example.com", true, &[]).await;
    let top = post(
        &app,
        &token,
        "/admin/divisions",
        json!({ "name": "Direksi" }),
    )
    .await;
    let ops = post(
        &app,
        &token,
        "/admin/divisions",
        json!({ "name": "Operasional", "parent_id": top }),
    )
    .await;
    let manager = post(
        &app,
        &token,
        "/admin/positions",
        json!({ "name": "Manager" }),
    )
    .await;
    let role = post(
        &app,
        &token,
        "/admin/roles",
        json!({ "division_id": ops, "position_id": manager }),
    )
    .await;

    let chart = tree(&app, &token).await;

    assert_eq!(names(&chart), ["Direksi", "Operasional", "System"]);
    assert_eq!(
        chart[1],
        json!({
            "id": ops,
            "parent_id": top,
            "name": "Operasional",
            "status": "active",
            "is_system": false,
            "version": 1,
            "roles": [{
                "id": role,
                "position": {
                    "id": manager,
                    "name": "Manager",
                    "rank": 1,
                    "is_cross_division": false,
                    "is_system": false,
                },
                "permission_count": 0,
                "account_count": 0,
                "version": 1,
            }],
        })
    );
    assert_eq!(chart[0]["parent_id"], Value::Null);
    assert_eq!(chart[0]["roles"], json!([]));
    assert_eq!(chart[2]["is_system"], true);
}

#[sqlx::test]
async fn roles_are_listed_by_rank_the_system_one_first_with_their_counts(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let token = app.admin_token("root@example.com", true, &[]).await;
    // Ranks: "Staff" 1, then "Boss" 2.
    let staff = app.seed_role("Exam", "Staff").await;
    app.seed_role("Exam", "Boss").await;
    for key in ["admin_org:read", "admin_org:write", "gone_module:read"] {
        sqlx::query("INSERT INTO admin_role_permissions (role_id, permission_key) VALUES ($1, $2)")
            .bind(staff)
            .bind(key)
            .execute(&pool)
            .await
            .unwrap();
    }
    sqlx::query(
        "INSERT INTO admin_accounts (id, role_id, email, name, password_hash)
         SELECT gen_random_uuid(), $1, 'n' || g || '@example.com', 'N', $2
           FROM generate_series(1, 2) g",
    )
    .bind(staff)
    .bind(ADMIN_PASSWORD_HASH)
    .execute(&pool)
    .await
    .unwrap();
    // A hidden Division stays in the list.
    sqlx::query("INSERT INTO admin_divisions (id, name, status) VALUES (gen_random_uuid(), 'Lama', 'inactive')")
        .execute(&pool)
        .await
        .unwrap();

    let chart = tree(&app, &token).await;

    assert_eq!(names(&chart), ["Exam", "Lama", "System"]);
    assert_eq!(chart[1]["status"], "inactive");
    let roles = chart[0]["roles"].as_array().unwrap();
    let ranks: Vec<i64> = roles
        .iter()
        .map(|r| r["position"]["rank"].as_i64().unwrap())
        .collect();
    assert_eq!(ranks, [1, 2]);
    assert_eq!(roles[0]["permission_count"], 2);
    assert_eq!(roles[0]["account_count"], 2);
    assert_eq!(chart[2]["roles"][0]["position"]["rank"], Value::Null);
    assert_eq!(chart[2]["roles"][0]["account_count"], 1);
}
