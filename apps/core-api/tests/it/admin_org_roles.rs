//! The Role endpoints of docs/modules/admin-organization/api.md through the real router (OR1, OR4,
//! OR5, OR6, OR8, OR9, OR10, AB1, AB2, AB3, T07).

#![expect(
    clippy::unwrap_used,
    reason = "test helpers: a failed seed or read must abort the test"
)]

use axum::http::StatusCode;
use futures::future::join_all;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::common::{TestApp, body_json};

const WHY: &str = "needed for the audit";
const KEY_AUDIT: &str = "admin_accounts.role_permissions";

fn keys_uri(role: Uuid) -> String {
    format!("/admin/roles/{role}/permissions")
}

fn key_body(keys: &[&str], version: i32) -> Value {
    json!({ "permissions": keys, "reason": WHY, "version": version })
}

async fn role_of(pool: &PgPool, account: Uuid) -> Uuid {
    sqlx::query_scalar("SELECT role_id FROM admin_accounts WHERE id = $1")
        .bind(account)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn stored_keys(pool: &PgPool, role: Uuid) -> Vec<String> {
    sqlx::query_scalar(
        "SELECT permission_key FROM admin_role_permissions WHERE role_id = $1 ORDER BY 1",
    )
    .bind(role)
    .fetch_all(pool)
    .await
    .unwrap()
}

async fn role_version(pool: &PgPool, role: Uuid) -> i32 {
    sqlx::query_scalar("SELECT version FROM admin_roles WHERE id = $1")
        .bind(role)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn audit_rows(app: &TestApp, action: &str) -> Vec<Value> {
    sqlx::query_scalar("SELECT payload FROM audit_logs WHERE action = $1 ORDER BY created_at, id")
        .bind(action)
        .fetch_all(app.pool())
        .await
        .unwrap()
}

/// A Super Admin token.
async fn root(app: &TestApp) -> String {
    app.admin_token("root@example.com", true, &[]).await
}

#[sqlx::test]
async fn a_role_detail_shows_the_pair_the_keys_and_the_account_count(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let token = root(&app).await;
    let holder = app
        .seed_admin("holder@example.com", false, &["admin_org:read"])
        .await;
    let role = role_of(&pool, holder).await;

    let res = app.get(&format!("/admin/roles/{role}"), Some(&token)).await;

    assert_eq!(res.status(), StatusCode::OK);
    let body = body_json(res).await;
    assert_eq!(body["id"], json!(role));
    assert_eq!(body["version"], 1);
    assert_eq!(body["account_count"], 1);
    assert_eq!(body["permissions"], json!(["admin_org:read"]));
    assert_eq!(body["division"]["name"], "Division of holder@example.com");
    assert_eq!(body["division"]["status"], "active");
    assert_eq!(body["position"]["name"], "Operator");
    assert_eq!(body["position"]["rank"], 1);
    assert_eq!(body["position"]["is_cross_division"], false);
    assert_eq!(body["position"]["is_system"], false);
}

#[sqlx::test]
async fn an_unknown_role_is_404_on_read_and_save(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let token = root(&app).await;
    let id = Uuid::now_v7();

    let read = app.get(&format!("/admin/roles/{id}"), Some(&token)).await;
    let save = app
        .put_json(&keys_uri(id), Some(&token), &key_body(&[], 1))
        .await;

    assert_eq!(read.status(), StatusCode::NOT_FOUND);
    assert_eq!(body_json(read).await["code"], "not_found");
    assert_eq!(save.status(), StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn a_key_set_is_replaced_as_a_whole_with_before_and_after_in_the_audit(pool: PgPool) {
    // OR6, OR10.
    let app = TestApp::new(pool.clone()).await;
    let token = root(&app).await;
    let role = app.seed_role("Exam", "Proctor").await;

    let first = app
        .put_json(
            &keys_uri(role),
            Some(&token),
            &key_body(&["admin_org:read"], 1),
        )
        .await;
    let second = app
        .put_json(
            &keys_uri(role),
            Some(&token),
            &key_body(&["admin_accounts:read", "admin_accounts:read"], 2),
        )
        .await;

    assert_eq!(first.status(), StatusCode::OK);
    assert_eq!(second.status(), StatusCode::OK);
    let second = body_json(second).await;
    assert_eq!(second["version"], 3);
    assert_eq!(second["permissions"], json!(["admin_accounts:read"]));
    assert_eq!(stored_keys(&pool, role).await, ["admin_accounts:read"]);
    let audit = audit_rows(&app, KEY_AUDIT).await;
    assert_eq!(audit.len(), 2);
    assert_eq!(audit[1]["reason"], WHY);
    assert_eq!(audit[1]["before"]["permissions"], json!(["admin_org:read"]));
    assert_eq!(
        audit[1]["after"]["permissions"],
        json!(["admin_accounts:read"])
    );
}

#[sqlx::test]
async fn a_key_set_change_applies_on_the_next_request(pool: PgPool) {
    // OR6, AC9: the holder loses and gains a key without a new login.
    let app = TestApp::new(pool.clone()).await;
    let token = root(&app).await;
    let holder = app
        .seed_admin("holder@example.com", false, &["admin_org:read"])
        .await;
    let holder_token = app.session_token(holder).await;
    let role = role_of(&pool, holder).await;
    let before = app
        .get("/admin/permissions", Some(&holder_token))
        .await
        .status();

    let set = app
        .put_json(
            &keys_uri(role),
            Some(&token),
            &key_body(&["admin_accounts:read"], 1),
        )
        .await;
    assert_eq!(set.status(), StatusCode::OK);
    let lost = app
        .get("/admin/permissions", Some(&holder_token))
        .await
        .status();
    let gained = app
        .get("/admin/accounts", Some(&holder_token))
        .await
        .status();

    assert_eq!(before, StatusCode::OK);
    assert_eq!(lost, StatusCode::FORBIDDEN);
    assert_eq!(gained, StatusCode::OK);
}

#[sqlx::test]
async fn a_key_the_actor_does_not_hold_is_403_on_add_and_on_remove(pool: PgPool) {
    // OR6, AB1: the actor writes the organization but holds no `admin_accounts:write`.
    let app = TestApp::new(pool.clone()).await;
    let actor = app
        .seed_admin(
            "ops@example.com",
            false,
            &["admin_org:read", "admin_org:write", "admin_accounts:read"],
        )
        .await;
    let token = app.session_token(actor).await;
    let own = role_of(&pool, actor).await;
    let holder = app
        .seed_admin(
            "holder@example.com",
            false,
            &["admin_accounts:read", "admin_accounts:write"],
        )
        .await;
    let other = role_of(&pool, holder).await;

    let add = app
        .put_json(
            &keys_uri(own),
            Some(&token),
            &key_body(
                &[
                    "admin_org:read",
                    "admin_org:write",
                    "admin_accounts:read",
                    "admin_accounts:write",
                ],
                1,
            ),
        )
        .await;
    let remove = app
        .put_json(&keys_uri(other), Some(&token), &key_body(&[], 1))
        .await;

    for res in [add, remove] {
        assert_eq!(res.status(), StatusCode::FORBIDDEN);
        let body = body_json(res).await;
        assert_eq!(body["code"], "permission_not_held");
        assert_eq!(body["details"][0]["path"], "permissions");
        assert_eq!(body["details"][0]["message"], "admin_accounts:write");
    }
    assert_eq!(stored_keys(&pool, other).await.len(), 2);
    assert_eq!(role_version(&pool, own).await, 1);
    assert!(audit_rows(&app, KEY_AUDIT).await.is_empty());
}

#[sqlx::test]
async fn an_unknown_key_or_a_missing_read_key_is_422_and_changes_nothing(pool: PgPool) {
    // OR6, S20: the registry rejects before any write.
    let app = TestApp::new(pool.clone()).await;
    let token = root(&app).await;
    let role = app.seed_role("Exam", "Proctor").await;

    let unknown = app
        .put_json(
            &keys_uri(role),
            Some(&token),
            &key_body(&["portal_exams:read", "admin_org:write;drop"], 1),
        )
        .await;
    let missing = app
        .put_json(
            &keys_uri(role),
            Some(&token),
            &key_body(&["admin_org:write"], 1),
        )
        .await;

    assert_eq!(unknown.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let unknown = body_json(unknown).await;
    assert_eq!(unknown["code"], "unknown_key");
    assert_eq!(unknown["details"].as_array().unwrap().len(), 2);
    assert_eq!(missing.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let missing = body_json(missing).await;
    assert_eq!(missing["code"], "missing_prerequisite");
    assert_eq!(missing["details"][0]["message"], "admin_org:read");
    assert!(stored_keys(&pool, role).await.is_empty());
    assert!(audit_rows(&app, KEY_AUDIT).await.is_empty());
}

#[sqlx::test]
async fn a_blank_reason_is_422(pool: PgPool) {
    // OR6, S14.
    let app = TestApp::new(pool).await;
    let token = root(&app).await;
    let role = app.seed_role("Exam", "Proctor").await;

    for reason in ["", "  ", "   x   "] {
        let res = app
            .put_json(
                &keys_uri(role),
                Some(&token),
                &json!({ "permissions": [], "reason": reason, "version": 1 }),
            )
            .await;
        let status = res.status();
        if reason == "   x   " {
            assert_eq!(status, StatusCode::OK, "{reason:?}");
        } else {
            assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{reason:?}");
        }
    }
}

#[sqlx::test]
async fn the_system_role_takes_no_key_set(pool: PgPool) {
    // OR8, AB2.
    let app = TestApp::new(pool.clone()).await;
    let root_id = app.seed_admin("root@example.com", true, &[]).await;
    let token = app.session_token(root_id).await;
    let role = role_of(&pool, root_id).await;

    let res = app
        .put_json(
            &keys_uri(role),
            Some(&token),
            &key_body(&["admin_org:read"], 1),
        )
        .await;
    let detail = body_json(app.get(&format!("/admin/roles/{role}"), Some(&token)).await).await;

    assert_eq!(res.status(), StatusCode::CONFLICT);
    assert_eq!(body_json(res).await["code"], "system_record");
    assert_eq!(detail["position"]["is_system"], true);
    assert_eq!(detail["position"]["rank"], Value::Null);
    assert_eq!(detail["permissions"], json!([]));
    assert!(stored_keys(&pool, role).await.is_empty());
}

#[sqlx::test]
async fn a_stale_or_future_version_is_409_and_the_first_keys_stay(pool: PgPool) {
    // OR9.
    let app = TestApp::new(pool.clone()).await;
    let token = root(&app).await;
    let role = app.seed_role("Exam", "Proctor").await;
    let first = app
        .put_json(
            &keys_uri(role),
            Some(&token),
            &key_body(&["admin_org:read"], 1),
        )
        .await;
    assert_eq!(first.status(), StatusCode::OK);

    for version in [1, 7] {
        let res = app
            .put_json(
                &keys_uri(role),
                Some(&token),
                &key_body(&["admin_accounts:read"], version),
            )
            .await;
        assert_eq!(res.status(), StatusCode::CONFLICT, "{version}");
        assert_eq!(body_json(res).await["code"], "stale_version");
    }
    assert_eq!(stored_keys(&pool, role).await, ["admin_org:read"]);
    assert_eq!(audit_rows(&app, KEY_AUDIT).await.len(), 1);
}

#[sqlx::test]
async fn the_same_key_set_is_200_and_writes_nothing(pool: PgPool) {
    // OR9.
    let app = TestApp::new(pool.clone()).await;
    let token = root(&app).await;
    let role = app.seed_role("Exam", "Proctor").await;
    let body = |version| key_body(&["admin_org:read"], version);
    app.put_json(&keys_uri(role), Some(&token), &body(1)).await;

    let same = app.put_json(&keys_uri(role), Some(&token), &body(2)).await;

    assert_eq!(same.status(), StatusCode::OK);
    assert_eq!(body_json(same).await["version"], 2);
    assert_eq!(audit_rows(&app, KEY_AUDIT).await.len(), 1);
}

#[sqlx::test]
async fn a_stored_key_outside_the_registry_does_not_block_a_save(pool: PgPool) {
    // S20: such a key is neither granted nor required.
    let app = TestApp::new(pool.clone()).await;
    let actor = app
        .seed_admin(
            "ops@example.com",
            false,
            &["admin_org:read", "admin_org:write"],
        )
        .await;
    let token = app.session_token(actor).await;
    let role = app.seed_role("Exam", "Proctor").await;
    sqlx::query(
        "INSERT INTO admin_role_permissions (role_id, permission_key) VALUES ($1, 'portal_exams:read')",
    )
    .bind(role)
    .execute(&pool)
    .await
    .unwrap();

    let res = app
        .put_json(
            &keys_uri(role),
            Some(&token),
            &key_body(&["admin_org:read"], 1),
        )
        .await;

    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(stored_keys(&pool, role).await, ["admin_org:read"]);
}

#[sqlx::test]
async fn ten_parallel_key_set_saves_at_one_version_one_wins(pool: PgPool) {
    // AB3, OR9, T07: ten sets at version 1.
    let app = TestApp::new(pool.clone()).await;
    let token = root(&app).await;
    let role = app.seed_role("Exam", "Proctor").await;
    let sets: [&[&str]; 10] = [
        &["admin_org:read"],
        &["admin_org:read", "admin_org:write"],
        &["admin_accounts:read"],
        &["admin_accounts:read", "admin_accounts:write"],
        &["admin_org:read", "admin_accounts:read"],
        &["admin_org:read", "admin_org:write", "admin_accounts:read"],
        &[
            "admin_org:read",
            "admin_accounts:read",
            "admin_accounts:write",
        ],
        &[
            "admin_org:read",
            "admin_org:write",
            "admin_accounts:read",
            "admin_accounts:write",
        ],
        &["admin_org:read"],
        &["admin_accounts:read"],
    ];
    let uri = keys_uri(role);

    let results = tokio::time::timeout(
        std::time::Duration::from_secs(30),
        join_all(sets.iter().map(|set| {
            let (app, uri, token) = (&app, &uri, &token);
            async move { app.put_json(uri, Some(token), &key_body(set, 1)).await }
        })),
    )
    .await
    .unwrap();

    let mut winners = Vec::new();
    let mut stale = 0;
    for res in results {
        match res.status() {
            StatusCode::OK => winners.push(body_json(res).await),
            StatusCode::CONFLICT => {
                assert_eq!(body_json(res).await["code"], "stale_version");
                stale += 1;
            }
            other => panic!("{other}"),
        }
    }
    assert_eq!((winners.len(), stale), (1, 9));
    assert_eq!(
        json!(stored_keys(&pool, role).await),
        winners[0]["permissions"]
    );
    assert_eq!(role_version(&pool, role).await, 2);
    assert_eq!(audit_rows(&app, KEY_AUDIT).await.len(), 1);
}

#[sqlx::test]
async fn an_account_move_keeps_the_role_versions(pool: PgPool) {
    // OR9: an Account is no part of the Role record.
    let app = TestApp::new(pool.clone()).await;
    let token = root(&app).await;
    let target = app.seed_admin("target@example.com", false, &[]).await;
    let old = role_of(&pool, target).await;
    let new = app.seed_role("Exam", "Proctor").await;

    let moved = app
        .post_json(
            &format!("/admin/accounts/{target}/role"),
            Some(&token),
            &json!({ "role_id": new, "reason": WHY, "version": 1 }),
        )
        .await;

    assert_eq!(moved.status(), StatusCode::OK);
    assert_eq!(role_version(&pool, old).await, 1);
    assert_eq!(role_version(&pool, new).await, 1);
}

const CREATE_AUDIT: &str = "admin_accounts.role_create";
const DELETE_AUDIT: &str = "admin_accounts.role_delete";

/// A top Division and a normal Position with no Role between them. Returns their ids.
async fn pair(pool: &PgPool, division: &str, position: &str) -> (Uuid, Uuid) {
    let division_id = Uuid::now_v7();
    sqlx::query("INSERT INTO admin_divisions (id, name) VALUES ($1, $2)")
        .bind(division_id)
        .bind(division)
        .execute(pool)
        .await
        .unwrap();
    let position_id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO admin_positions (id, name, rank)
         SELECT $1, $2, COALESCE(max(rank), 0) + 1 FROM admin_positions",
    )
    .bind(position_id)
    .bind(position)
    .execute(pool)
    .await
    .unwrap();
    (division_id, position_id)
}

fn role_body(division: Uuid, position: Uuid) -> Value {
    json!({ "division_id": division, "position_id": position })
}

async fn role_count(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM admin_roles")
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn code_of(res: axum::response::Response) -> (StatusCode, String) {
    let status = res.status();
    let code = body_json(res).await["code"].as_str().unwrap().to_owned();
    (status, code)
}

#[sqlx::test]
async fn a_new_role_has_no_key_and_is_audited(pool: PgPool) {
    // OR5, OR10.
    let app = TestApp::new(pool.clone()).await;
    let token = root(&app).await;
    let (division, position) = pair(&pool, "Exam", "Proctor").await;

    let res = app
        .post_json("/admin/roles", Some(&token), &role_body(division, position))
        .await;

    assert_eq!(res.status(), StatusCode::CREATED);
    let body = body_json(res).await;
    assert_eq!(body["division"]["id"], json!(division));
    assert_eq!(body["position"]["id"], json!(position));
    assert_eq!(body["permissions"], json!([]));
    assert_eq!(body["account_count"], 0);
    assert_eq!(body["version"], 1);
    let audit = audit_rows(&app, CREATE_AUDIT).await;
    assert_eq!(audit.len(), 1);
    assert_eq!(audit[0]["after"]["name"], "Exam \u{b7} Proctor");
    assert_eq!(audit[0]["after"]["division_id"], json!(division));
    assert_eq!(audit[0]["after"]["position_id"], json!(position));
}

#[sqlx::test]
async fn a_role_needs_an_active_division_and_a_known_pair(pool: PgPool) {
    // OR5.
    let app = TestApp::new(pool.clone()).await;
    let token = root(&app).await;
    let (division, position) = pair(&pool, "Exam", "Proctor").await;
    let (hidden, _) = pair(&pool, "Arsip", "Juru Arsip").await;
    sqlx::query("UPDATE admin_divisions SET status = 'inactive' WHERE id = $1")
        .bind(hidden)
        .execute(&pool)
        .await
        .unwrap();
    let before = role_count(&pool).await;
    let post = |body: Value| {
        let (app, token) = (&app, &token);
        async move { code_of(app.post_json("/admin/roles", Some(token), &body).await).await }
    };

    let inactive = post(role_body(hidden, position)).await;
    let no_division = post(role_body(Uuid::now_v7(), position)).await;
    let no_position = post(role_body(division, Uuid::now_v7())).await;
    let missing = post(json!({ "division_id": division })).await;

    assert_eq!(inactive, (StatusCode::CONFLICT, "inactive".into()));
    assert_eq!(no_division, (StatusCode::NOT_FOUND, "not_found".into()));
    assert_eq!(no_position, (StatusCode::NOT_FOUND, "not_found".into()));
    assert_eq!(missing.0, StatusCode::BAD_REQUEST); // a body without a field
    assert_eq!(role_count(&pool).await, before);
    assert!(audit_rows(&app, CREATE_AUDIT).await.is_empty());
}

#[sqlx::test]
async fn a_second_role_of_the_pair_is_role_exists(pool: PgPool) {
    // OR5.
    let app = TestApp::new(pool.clone()).await;
    let token = root(&app).await;
    let (division, position) = pair(&pool, "Exam", "Proctor").await;
    let body = role_body(division, position);
    app.post_json("/admin/roles", Some(&token), &body).await;

    let res = app.post_json("/admin/roles", Some(&token), &body).await;

    assert_eq!(
        code_of(res).await,
        (StatusCode::CONFLICT, "role_exists".into())
    );
    assert_eq!(audit_rows(&app, CREATE_AUDIT).await.len(), 1);
}

#[sqlx::test]
async fn a_system_division_or_position_takes_no_new_role(pool: PgPool) {
    // OR5, OR8, AB2.
    let app = TestApp::new(pool.clone()).await;
    let root_id = app.seed_admin("root@example.com", true, &[]).await;
    let token = app.session_token(root_id).await;
    let (division, position) = pair(&pool, "Exam", "Proctor").await;
    let system: (Uuid, Uuid) =
        sqlx::query_as("SELECT division_id, position_id FROM admin_roles WHERE id = $1")
            .bind(role_of(&pool, root_id).await)
            .fetch_one(&pool)
            .await
            .unwrap();
    let before = role_count(&pool).await;

    for body in [role_body(system.0, position), role_body(division, system.1)] {
        let res = app.post_json("/admin/roles", Some(&token), &body).await;
        assert_eq!(
            code_of(res).await,
            (StatusCode::CONFLICT, "system_record".into())
        );
    }
    assert_eq!(role_count(&pool).await, before);
}

#[sqlx::test]
async fn the_2001st_role_is_limit_reached(pool: PgPool) {
    // OR1.
    let app = TestApp::new(pool.clone()).await;
    let token = root(&app).await;
    let (division, position) = pair(&pool, "Exam", "Proctor").await;
    let missing = 2000 - role_count(&pool).await;
    sqlx::query(
        "WITH d AS (
            INSERT INTO admin_divisions (id, name)
            SELECT gen_random_uuid(), 'D' || g FROM generate_series(1, $1) g RETURNING id
         )
         INSERT INTO admin_roles (id, division_id, position_id)
         SELECT gen_random_uuid(), d.id, $2 FROM d",
    )
    .bind(missing)
    .bind(position)
    .execute(&pool)
    .await
    .unwrap();

    let res = app
        .post_json("/admin/roles", Some(&token), &role_body(division, position))
        .await;

    assert_eq!(
        code_of(res).await,
        (StatusCode::CONFLICT, "limit_reached".into())
    );
    assert_eq!(role_count(&pool).await, 2000);
}

#[sqlx::test]
async fn ten_parallel_creates_of_one_pair_make_one_role(pool: PgPool) {
    // AB3, T07.
    let app = TestApp::new(pool.clone()).await;
    let token = root(&app).await;
    let (division, position) = pair(&pool, "Exam", "Proctor").await;
    let body = role_body(division, position);
    let before = role_count(&pool).await;

    let results = tokio::time::timeout(
        std::time::Duration::from_secs(30),
        join_all((0..10).map(|_| {
            let (app, token, body) = (&app, &token, &body);
            async move { app.post_json("/admin/roles", Some(token), body).await }
        })),
    )
    .await
    .unwrap();

    let mut statuses = Vec::new();
    for res in results {
        if res.status() == StatusCode::CREATED {
            statuses.push("created".to_owned());
        } else {
            statuses.push(code_of(res).await.1);
        }
    }
    assert_eq!(statuses.iter().filter(|s| *s == "created").count(), 1);
    assert_eq!(statuses.iter().filter(|s| *s == "role_exists").count(), 9);
    assert_eq!(role_count(&pool).await, before + 1);
    assert_eq!(audit_rows(&app, CREATE_AUDIT).await.len(), 1);
}

#[sqlx::test]
async fn a_deleted_role_keeps_its_name_pair_and_keys_in_the_audit(pool: PgPool) {
    // OR4, OR10.
    let app = TestApp::new(pool.clone()).await;
    let token = root(&app).await;
    let role = app.seed_role("Exam", "Proctor").await;
    app.put_json(
        &keys_uri(role),
        Some(&token),
        &key_body(&["admin_org:read"], 1),
    )
    .await;

    let res = app
        .delete(&format!("/admin/roles/{role}"), Some(&token))
        .await;

    assert_eq!(res.status(), StatusCode::NO_CONTENT);
    assert!(stored_keys(&pool, role).await.is_empty());
    let gone = app.get(&format!("/admin/roles/{role}"), Some(&token)).await;
    assert_eq!(gone.status(), StatusCode::NOT_FOUND);
    let audit = audit_rows(&app, DELETE_AUDIT).await;
    assert_eq!(audit.len(), 1);
    let before = &audit[0]["before"];
    assert_eq!(before["name"], "Exam \u{b7} Proctor");
    assert_eq!(before["division"], "Exam");
    assert_eq!(before["position"], "Proctor");
    assert_eq!(before["permissions"], json!(["admin_org:read"]));
    assert!(before["division_id"].is_string() && before["position_id"].is_string());
}

#[sqlx::test]
async fn a_role_with_an_account_or_of_the_system_is_not_deleted(pool: PgPool) {
    // OR4, OR8, AB2.
    let app = TestApp::new(pool.clone()).await;
    let root_id = app.seed_admin("root@example.com", true, &[]).await;
    let token = app.session_token(root_id).await;
    let held = app.seed_admin("holder@example.com", false, &[]).await;
    let used = role_of(&pool, held).await;
    let system = role_of(&pool, root_id).await;
    let delete = |id: Uuid| {
        let (app, token) = (&app, &token);
        async move { code_of(app.delete(&format!("/admin/roles/{id}"), Some(token)).await).await }
    };

    assert_eq!(delete(used).await, (StatusCode::CONFLICT, "in_use".into()));
    assert_eq!(
        delete(system).await,
        (StatusCode::CONFLICT, "system_record".into())
    );
    assert_eq!(
        delete(Uuid::now_v7()).await,
        (StatusCode::NOT_FOUND, "not_found".into())
    );
    assert_eq!(role_count(&pool).await, 2);
    assert!(audit_rows(&app, DELETE_AUDIT).await.is_empty());
}

#[sqlx::test]
async fn an_unused_role_with_a_key_the_actor_lacks_is_not_deleted(pool: PgPool) {
    // OR4, AB7: else a delete and a create strip keys that the actor does not hold.
    let app = TestApp::new(pool.clone()).await;
    let token = app
        .admin_token(
            "ops@example.com",
            false,
            &["admin_org:read", "admin_org:write"],
        )
        .await;
    let lacking = app.seed_role("Exam", "Proctor").await;
    let holding = app.seed_role("Arsip", "Proctor").await;
    for (role, key) in [
        (lacking, "admin_accounts:read"),
        (holding, "admin_org:read"),
    ] {
        sqlx::query("INSERT INTO admin_role_permissions (role_id, permission_key) VALUES ($1, $2)")
            .bind(role)
            .bind(key)
            .execute(&pool)
            .await
            .unwrap();
    }

    let refused = app
        .delete(&format!("/admin/roles/{lacking}"), Some(&token))
        .await;
    let allowed = app
        .delete(&format!("/admin/roles/{holding}"), Some(&token))
        .await;

    assert_eq!(refused.status(), StatusCode::FORBIDDEN);
    let body = body_json(refused).await;
    assert_eq!(body["code"], "permission_not_held");
    assert_eq!(body["details"][0]["path"], "permissions");
    assert_eq!(body["details"][0]["message"], "admin_accounts:read");
    assert_eq!(stored_keys(&pool, lacking).await, ["admin_accounts:read"]);
    assert_eq!(allowed.status(), StatusCode::NO_CONTENT);
    assert_eq!(audit_rows(&app, DELETE_AUDIT).await.len(), 1);
}

#[sqlx::test]
async fn a_used_role_is_in_use_before_its_keys_are_checked(pool: PgPool) {
    // OR4, AB7: the key check comes after `in_use`.
    let app = TestApp::new(pool.clone()).await;
    let token = app
        .admin_token(
            "ops@example.com",
            false,
            &["admin_org:read", "admin_org:write"],
        )
        .await;
    let holder = app
        .seed_admin("holder@example.com", false, &["admin_accounts:read"])
        .await;
    let used = role_of(&pool, holder).await;

    let res = app
        .delete(&format!("/admin/roles/{used}"), Some(&token))
        .await;

    assert_eq!(code_of(res).await, (StatusCode::CONFLICT, "in_use".into()));
}
