//! The organization tables (ADR 0020): system records, names, ranks, and what an Account gets from its Role.

#![expect(
    clippy::unwrap_used,
    reason = "test helpers: a failed seed or read must abort the test"
)]

use axum::http::StatusCode;
use core_api::{CreateAdminInput, create_admin};
use secrecy::SecretString;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::common::{ADMIN_PASSWORD, TestApp, body_json};

const WHY: &str = "needed for the audit";

async fn first_admin(pool: &PgPool, email: &str) -> Uuid {
    create_admin(
        pool,
        CreateAdminInput {
            email: email.to_owned(),
            name: "First Admin".to_owned(),
            password: SecretString::from(ADMIN_PASSWORD.to_owned()),
        },
    )
    .await
    .unwrap()
    .account_id
}

/// A normal Position and a Division with its Role. Returns the Role id.
async fn role(pool: &PgPool, division: &str, parent: Option<&str>, position: &str) -> Uuid {
    let parent_id: Option<Uuid> = match parent {
        Some(name) => Some(
            sqlx::query_scalar("SELECT id FROM admin_divisions WHERE name = $1")
                .bind(name)
                .fetch_one(pool)
                .await
                .unwrap(),
        ),
        None => None,
    };
    sqlx::query(
        "INSERT INTO admin_divisions (id, parent_id, name) VALUES ($1, $2, $3)
         ON CONFLICT (parent_id, lower(name)) DO NOTHING",
    )
    .bind(Uuid::now_v7())
    .bind(parent_id)
    .bind(division)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO admin_positions (id, name, rank)
         SELECT $1, $2, COALESCE(max(rank), 0) + 1 FROM admin_positions
         ON CONFLICT (lower(name)) DO NOTHING",
    )
    .bind(Uuid::now_v7())
    .bind(position)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query_scalar(
        "INSERT INTO admin_roles (id, division_id, position_id)
         SELECT $1, d.id, p.id FROM admin_divisions d, admin_positions p
          WHERE d.name = $2 AND p.name = $3 RETURNING id",
    )
    .bind(Uuid::now_v7())
    .bind(division)
    .bind(position)
    .fetch_one(pool)
    .await
    .unwrap()
}

fn refused(result: Result<sqlx::postgres::PgQueryResult, sqlx::Error>, sql: &str) {
    let message = result.map(|_| ()).unwrap_err().to_string();
    assert!(message.contains("system_record"), "{sql}: {message}");
}

#[sqlx::test]
async fn create_admin_makes_the_system_records_and_the_four_positions(pool: PgPool) {
    let account = first_admin(&pool, "root@example.com").await;
    first_admin(&pool, "second@example.com").await;

    let system: (String, bool, String, bool, Option<i32>) = sqlx::query_as(
        "SELECT d.name, d.is_system, p.name, p.is_system, p.rank
           FROM admin_accounts a
           JOIN admin_roles r ON r.id = a.role_id
           JOIN admin_divisions d ON d.id = r.division_id
           JOIN admin_positions p ON p.id = r.position_id
          WHERE a.id = $1",
    )
    .bind(account)
    .fetch_one(&pool)
    .await
    .unwrap();
    let normal: Vec<(String, i32, bool)> = sqlx::query_as(
        "SELECT name, rank, is_cross_division FROM admin_positions WHERE NOT is_system ORDER BY rank",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    let counts: (i64, i64, i64) = sqlx::query_as(
        "SELECT (SELECT count(*) FROM admin_divisions), (SELECT count(*) FROM admin_positions),
                (SELECT count(*) FROM admin_roles)",
    )
    .fetch_one(&pool)
    .await
    .unwrap();

    assert_eq!(
        system,
        ("System".into(), true, "Super Admin".into(), true, None)
    );
    let expected: Vec<(String, i32, bool)> = vec![
        ("C-Level".into(), 1, true),
        ("Manager".into(), 2, false),
        ("Kepala Unit".into(), 3, false),
        ("Staff".into(), 4, false),
    ];
    assert_eq!(normal, expected);
    assert_eq!(counts, (1, 5, 1));
}

#[sqlx::test]
async fn a_system_record_is_refused_on_every_path(pool: PgPool) {
    // OR8, D13: the database is the second protection.
    first_admin(&pool, "root@example.com").await;
    role(&pool, "Keuangan", None, "Auditor").await;

    for sql in [
        "UPDATE admin_divisions SET name = 'x' WHERE is_system",
        "UPDATE admin_divisions SET is_system = true WHERE NOT is_system",
        "DELETE FROM admin_divisions WHERE is_system",
        "UPDATE admin_positions SET name = 'x' WHERE is_system",
        "UPDATE admin_positions SET is_system = true, rank = NULL WHERE name = 'Auditor'",
        "DELETE FROM admin_positions WHERE is_system",
        "UPDATE admin_roles SET version = version + 1
          WHERE position_id IN (SELECT id FROM admin_positions WHERE is_system)",
        "UPDATE admin_roles SET position_id = (SELECT id FROM admin_positions WHERE is_system)
          WHERE position_id IN (SELECT id FROM admin_positions WHERE name = 'Auditor')",
        "DELETE FROM admin_roles
          WHERE position_id IN (SELECT id FROM admin_positions WHERE is_system)",
        "INSERT INTO admin_role_permissions (role_id, permission_key)
         SELECT r.id, 'admin_org:read' FROM admin_roles r
           JOIN admin_positions p ON p.id = r.position_id WHERE p.is_system",
    ] {
        refused(sqlx::query(sql).execute(&pool).await, sql);
    }
}

#[sqlx::test]
async fn the_app_role_cannot_make_a_system_record(pool: PgPool) {
    // OR8, S17: only create-admin, on the login of the table owner, makes one.
    first_admin(&pool, "root@example.com").await;
    role(&pool, "Keuangan", None, "Auditor").await;

    for (sql, code) in [
        (
            "INSERT INTO admin_divisions (id, name, is_system) VALUES (gen_random_uuid(), 'x', true)",
            "42501",
        ),
        (
            "INSERT INTO admin_positions (id, name, is_system) VALUES (gen_random_uuid(), 'x', true)",
            "42501",
        ),
        (
            "INSERT INTO admin_roles (id, division_id, position_id)
             SELECT gen_random_uuid(), d.id, p.id FROM admin_divisions d, admin_positions p
              WHERE d.name = 'Keuangan' AND p.is_system",
            "23514",
        ),
    ] {
        let mut tx = pool.begin().await.unwrap();
        sqlx::query("SET LOCAL ROLE aksara_app")
            .execute(&mut *tx)
            .await
            .unwrap();
        let error = sqlx::query(sql).execute(&mut *tx).await.unwrap_err();
        let found = error
            .as_database_error()
            .and_then(|e| e.code().map(|c| c.to_string()));
        assert_eq!(found.as_deref(), Some(code), "{sql}");
    }
}

#[sqlx::test]
async fn names_are_unique_among_siblings_and_ranks_are_unique(pool: PgPool) {
    // OR2: the same name is free below another parent.
    role(&pool, "Operasional", None, "Staff").await;
    role(&pool, "Gudang", Some("Operasional"), "Staff").await;
    sqlx::query(
        "INSERT INTO admin_divisions (id, parent_id, name)
         SELECT gen_random_uuid(), id, 'Operasional' FROM admin_divisions WHERE name = 'Gudang'",
    )
    .execute(&pool)
    .await
    .unwrap();

    for (sql, constraint) in [
        (
            "INSERT INTO admin_divisions (id, name) VALUES (gen_random_uuid(), 'OPERASIONAL')",
            "admin_divisions_sibling_name_uq",
        ),
        (
            "INSERT INTO admin_positions (id, name, rank) VALUES (gen_random_uuid(), 'staff', 9)",
            "admin_positions_name_uq",
        ),
        (
            "INSERT INTO admin_positions (id, name, rank) VALUES (gen_random_uuid(), 'Other', 1)",
            "admin_positions_rank_uq",
        ),
        (
            "INSERT INTO admin_positions (id, name, rank) VALUES (gen_random_uuid(), 'No rank', NULL)",
            "admin_positions_system_rank_ck",
        ),
        (
            "UPDATE admin_divisions SET parent_id = id WHERE name = 'Gudang'",
            "admin_divisions_parent_ck",
        ),
        (
            "INSERT INTO admin_roles (id, division_id, position_id)
             SELECT gen_random_uuid(), division_id, position_id FROM admin_roles LIMIT 1",
            "admin_roles_pair_uq",
        ),
    ] {
        let error = sqlx::query(sql).execute(&pool).await.unwrap_err();
        let name = error
            .as_database_error()
            .and_then(|e| e.constraint().map(str::to_owned));
        assert_eq!(name.as_deref(), Some(constraint), "{sql}: {error}");
    }
}

#[sqlx::test]
async fn me_shows_the_division_the_position_with_its_rank_and_the_role(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let root = first_admin(&pool, "root@example.com").await;
    app.enroll(root).await;
    let token = app.session_token(root).await;

    let me = body_json(app.get("/admin/me", Some(&token)).await).await;

    assert_eq!(me["division"]["name"], "System");
    assert_eq!(me["position"]["name"], "Super Admin");
    assert_eq!(me["position"]["rank"], Value::Null);
    assert!(me["role"]["id"].is_string(), "{me}");
    assert_eq!(me["all_permissions"], true);
    assert_eq!(me["permissions"].as_array().unwrap().len(), 4);
    assert_eq!(me["references"], json!(["role"]));
}

#[sqlx::test]
async fn role_options_show_the_pair_and_the_path_of_the_parents(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let root = first_admin(&pool, "root@example.com").await;
    app.enroll(root).await;
    let root_token = app.session_token(root).await;
    let limited = app
        .seed_admin("op@example.com", false, &["admin_accounts:write"])
        .await;
    let limited_token = app.session_token(limited).await;
    let top = role(&pool, "Direksi", None, "Manager").await;
    role(&pool, "Operasional", Some("Direksi"), "Manager").await;
    let deep = role(&pool, "Gudang", Some("Operasional"), "Kasir").await;
    let hidden = role(&pool, "Arsip", None, "Kasir").await;
    sqlx::query("UPDATE admin_divisions SET status = 'inactive' WHERE name = 'Arsip'")
        .execute(&pool)
        .await
        .unwrap();

    let by_division = body_json(
        app.get("/admin/roles/options?q=gudang", Some(&root_token))
            .await,
    )
    .await;
    let by_position = body_json(
        app.get("/admin/roles/options?q=manager", Some(&limited_token))
            .await,
    )
    .await;
    let all = body_json(app.get("/admin/roles/options", Some(&root_token)).await).await;
    let limited_all = body_json(app.get("/admin/roles/options", Some(&limited_token)).await).await;

    assert_eq!(
        by_division["items"],
        json!([{ "id": deep, "label": "Gudang · Kasir", "hint": "Direksi / Operasional" }])
    );
    assert_eq!(by_position["items"][0]["id"], json!(top));
    assert_eq!(by_position["items"][0]["hint"], Value::Null);
    let labels = |body: &Value| -> Vec<String> {
        body["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|item| item["label"].as_str().unwrap().to_owned())
            .collect()
    };
    assert!(
        labels(&all).contains(&"System · Super Admin".to_owned()),
        "{all}"
    );
    assert!(
        !labels(&limited_all).contains(&"System · Super Admin".to_owned()),
        "{limited_all}"
    );
    assert!(
        all["items"]
            .as_array()
            .unwrap()
            .iter()
            .all(|item| item["id"] != json!(hidden)),
        "{all}"
    );
}

#[sqlx::test]
async fn an_account_moves_onto_an_active_role(pool: PgPool) {
    // OR6, BR24: the move takes a role_id and the version.
    let app = TestApp::new(pool.clone()).await;
    let root = first_admin(&pool, "root@example.com").await;
    app.enroll(root).await;
    let token = app.session_token(root).await;
    let target = app.seed_admin("target@example.com", false, &[]).await;
    let open = role(&pool, "Keuangan", None, "Kasir").await;
    let hidden = role(&pool, "Arsip", None, "Kasir").await;
    sqlx::query("UPDATE admin_divisions SET status = 'inactive' WHERE name = 'Arsip'")
        .execute(&pool)
        .await
        .unwrap();
    let uri = format!("/admin/accounts/{target}/role");

    let closed = app
        .post_json(
            &uri,
            Some(&token),
            &json!({ "role_id": hidden, "reason": WHY, "version": 1 }),
        )
        .await;
    let moved = app
        .post_json(
            &uri,
            Some(&token),
            &json!({ "role_id": open, "reason": WHY, "version": 1 }),
        )
        .await;
    let listed = body_json(
        app.get(&format!("/admin/accounts?role_id={open}"), Some(&token))
            .await,
    )
    .await;

    assert_eq!(closed.status(), StatusCode::CONFLICT);
    assert_eq!(body_json(closed).await["code"], "inactive");
    assert_eq!(moved.status(), StatusCode::OK);
    let moved = body_json(moved).await;
    assert_eq!(moved["role"]["id"], json!(open));
    assert_eq!(moved["division"]["name"], "Keuangan");
    assert_eq!(moved["position"]["name"], "Kasir");
    assert_eq!(moved["all_permissions"], false);
    assert_eq!(listed["items"].as_array().unwrap().len(), 1);
}
