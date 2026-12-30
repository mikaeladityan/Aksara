//! The Division endpoints of docs/modules/admin-organization/api.md through the real router (OR1 to
//! OR4, OR8 to OR10, AB2, AC2, AC4, AC5).

#![expect(
    clippy::unwrap_used,
    reason = "test helpers: a failed seed or read must abort the test"
)]

use axum::{http::StatusCode, response::Response};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::common::{TestApp, body_json};

const URI: &str = "/admin/divisions";
const WHY: &str = "restructure of the team";

fn uri(id: Uuid) -> String {
    format!("{URI}/{id}")
}

/// A Super Admin token. Its Division "System" is the only system one.
async fn root(app: &TestApp) -> String {
    app.admin_token("root@example.com", true, &[]).await
}

async fn audit_rows(app: &TestApp, action: &str) -> Vec<Value> {
    sqlx::query_scalar("SELECT payload FROM audit_logs WHERE action = $1 ORDER BY created_at, id")
        .bind(action)
        .fetch_all(app.pool())
        .await
        .unwrap()
}

async fn code_of(res: Response) -> (StatusCode, String) {
    let status = res.status();
    let code = body_json(res).await["code"].as_str().unwrap().to_owned();
    (status, code)
}

fn conflict(code: &str) -> (StatusCode, String) {
    (StatusCode::CONFLICT, code.to_owned())
}

/// (parent, name, status, version) of one Division.
async fn row(pool: &PgPool, id: Uuid) -> (Option<Uuid>, String, String, i32) {
    sqlx::query_as(
        "SELECT parent_id, name, status::text, version FROM admin_divisions WHERE id = $1",
    )
    .bind(id)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn system_id(pool: &PgPool) -> Uuid {
    sqlx::query_scalar("SELECT id FROM admin_divisions WHERE is_system")
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn count(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM admin_divisions WHERE NOT is_system")
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn create(app: &TestApp, token: &str, name: &str, parent: Option<Uuid>) -> Uuid {
    let res = app
        .post_json(
            URI,
            Some(token),
            &json!({ "name": name, "parent_id": parent }),
        )
        .await;
    assert_eq!(res.status(), StatusCode::CREATED, "{name}");
    body_json(res).await["id"]
        .as_str()
        .unwrap()
        .parse()
        .unwrap()
}

/// Divisions "<prefix>1" to "<prefix>n", each below the one before. Returns them top first.
async fn chain(app: &TestApp, token: &str, prefix: &str, length: usize) -> Vec<Uuid> {
    let mut ids: Vec<Uuid> = Vec::new();
    for n in 1..=length {
        let parent = ids.last().copied();
        ids.push(create(app, token, &format!("{prefix}{n}"), parent).await);
    }
    ids
}

async fn hide(app: &TestApp, token: &str, id: Uuid) -> Response {
    app.post_json(
        &format!("{}/hide", uri(id)),
        Some(token),
        &json!({ "reason": WHY }),
    )
    .await
}

async fn show(app: &TestApp, token: &str, id: Uuid) -> Response {
    app.post_json(
        &format!("{}/show", uri(id)),
        Some(token),
        &json!({ "reason": WHY }),
    )
    .await
}

async fn patch(app: &TestApp, token: &str, id: Uuid, body: Value) -> Response {
    app.patch_json(&uri(id), Some(token), &body).await
}

#[sqlx::test]
async fn a_division_is_created_at_the_top_or_below_a_parent_and_is_audited(pool: PgPool) {
    // OR2, OR10.
    let app = TestApp::new(pool.clone()).await;
    let token = root(&app).await;
    let top = create(&app, &token, "  Direksi  ", None).await;

    let res = app
        .post_json(
            URI,
            Some(&token),
            &json!({ "name": "Operasional", "parent_id": top }),
        )
        .await;

    assert_eq!(res.status(), StatusCode::CREATED);
    let body = body_json(res).await;
    assert_eq!(body["name"], "Operasional");
    assert_eq!(body["parent_id"], top.to_string());
    assert_eq!(body["status"], "active");
    assert_eq!(body["is_system"], false);
    assert_eq!(body["version"], 1);
    assert_eq!(row(&pool, top).await.1, "Direksi");
    let audit = audit_rows(&app, "admin_accounts.division_create").await;
    assert_eq!(audit.len(), 2);
    assert_eq!(
        audit[1]["after"],
        json!({ "name": "Operasional", "parent_id": top })
    );
}

#[sqlx::test]
async fn a_name_is_unique_among_siblings_only_and_has_1_to_100_characters(pool: PgPool) {
    // OR2.
    let app = TestApp::new(pool.clone()).await;
    let token = root(&app).await;
    let top = create(&app, &token, "Direksi", None).await;
    let other = create(&app, &token, "Lain", None).await;
    create(&app, &token, "Umum", Some(top)).await;
    create(&app, &token, "Umum", Some(other)).await;

    for body in [
        json!({ "name": "direksi" }),
        json!({ "name": "UMUM", "parent_id": top }),
    ] {
        let res = app.post_json(URI, Some(&token), &body).await;
        assert_eq!(code_of(res).await, conflict("name_taken"), "{body}");
    }
    for name in [String::new(), "   ".into(), "x".repeat(101)] {
        let res = app
            .post_json(URI, Some(&token), &json!({ "name": name }))
            .await;
        assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY, "{name:?}");
    }
    assert_eq!(count(&pool).await, 4);
}

#[sqlx::test]
async fn a_parent_must_exist_be_active_and_not_be_the_system_division(pool: PgPool) {
    // OR3, OR8.
    let app = TestApp::new(pool.clone()).await;
    let token = root(&app).await;
    let hidden = create(&app, &token, "Lama", None).await;
    assert_eq!(hide(&app, &token, hidden).await.status(), StatusCode::OK);
    let system = system_id(&pool).await;

    for (parent, expected) in [
        (Uuid::now_v7(), (StatusCode::NOT_FOUND, "not_found".into())),
        (hidden, conflict("inactive")),
        (system, conflict("system_record")),
    ] {
        let res = app
            .post_json(
                URI,
                Some(&token),
                &json!({ "name": "Baru", "parent_id": parent }),
            )
            .await;
        assert_eq!(code_of(res).await, expected);
    }
    assert_eq!(count(&pool).await, 1);
}

#[sqlx::test]
async fn the_11th_level_is_limit_reached(pool: PgPool) {
    // OR1.
    let app = TestApp::new(pool.clone()).await;
    let token = root(&app).await;
    let levels = chain(&app, &token, "L", 10).await;

    let res = app
        .post_json(
            URI,
            Some(&token),
            &json!({ "name": "L11", "parent_id": levels[9] }),
        )
        .await;

    assert_eq!(code_of(res).await, conflict("limit_reached"));
}

#[sqlx::test]
async fn the_501st_division_is_limit_reached(pool: PgPool) {
    // OR1.
    let app = TestApp::new(pool.clone()).await;
    let token = root(&app).await;
    sqlx::query(
        "INSERT INTO admin_divisions (id, name)
         SELECT gen_random_uuid(), 'D' || g FROM generate_series(1, 499) g",
    )
    .execute(&pool)
    .await
    .unwrap();

    let res = app
        .post_json(URI, Some(&token), &json!({ "name": "One more" }))
        .await;

    assert_eq!(code_of(res).await, conflict("limit_reached"));
    assert_eq!(count(&pool).await, 499);
}

#[sqlx::test]
async fn a_rename_and_a_move_add_one_to_the_version_and_keep_before_and_after(pool: PgPool) {
    // OR9, OR10. An absent parent_id keeps the parent; null moves to the top.
    let app = TestApp::new(pool.clone()).await;
    let token = root(&app).await;
    let a = create(&app, &token, "A", None).await;
    let b = create(&app, &token, "B", Some(a)).await;
    let c = create(&app, &token, "C", None).await;

    let renamed = patch(&app, &token, b, json!({ "name": "Bee", "version": 1 })).await;
    assert_eq!(renamed.status(), StatusCode::OK);
    assert_eq!(
        row(&pool, b).await,
        (Some(a), "Bee".into(), "active".into(), 2)
    );
    let moved = patch(&app, &token, b, json!({ "parent_id": c, "version": 2 })).await;
    assert_eq!(body_json(moved).await["parent_id"], c.to_string());
    let top = patch(&app, &token, b, json!({ "parent_id": null, "version": 3 })).await;

    assert_eq!(top.status(), StatusCode::OK);
    assert_eq!(
        row(&pool, b).await,
        (None, "Bee".into(), "active".into(), 4)
    );
    let audit = audit_rows(&app, "admin_accounts.division_update").await;
    assert_eq!(audit.len(), 3);
    assert_eq!(audit[0]["before"], json!({ "name": "B" }));
    assert_eq!(audit[0]["after"], json!({ "name": "Bee" }));
    assert_eq!(audit[1]["before"], json!({ "parent_id": a }));
    assert_eq!(audit[1]["after"], json!({ "parent_id": c }));
    assert_eq!(audit[2]["after"], json!({ "parent_id": null }));
}

#[sqlx::test]
async fn an_edit_that_changes_nothing_writes_nothing(pool: PgPool) {
    // OR9.
    let app = TestApp::new(pool.clone()).await;
    let token = root(&app).await;
    let a = create(&app, &token, "A", None).await;
    let b = create(&app, &token, "B", Some(a)).await;

    let res = patch(
        &app,
        &token,
        b,
        json!({ "name": " B ", "parent_id": a, "version": 1 }),
    )
    .await;

    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(body_json(res).await["version"], 1);
    assert!(
        audit_rows(&app, "admin_accounts.division_update")
            .await
            .is_empty()
    );
}

#[sqlx::test]
async fn a_move_onto_itself_or_below_itself_is_division_cycle(pool: PgPool) {
    // OR1, AC2.
    let app = TestApp::new(pool.clone()).await;
    let token = root(&app).await;
    let levels = chain(&app, &token, "L", 3).await;

    for parent in [levels[0], levels[1], levels[2]] {
        let res = patch(
            &app,
            &token,
            levels[0],
            json!({ "parent_id": parent, "version": 1 }),
        )
        .await;
        assert_eq!(code_of(res).await, conflict("division_cycle"));
    }
    assert_eq!(row(&pool, levels[0]).await.0, None);
}

#[sqlx::test]
async fn a_move_counts_the_depth_of_the_moved_subtree(pool: PgPool) {
    // OR1: 8 levels above a subtree of 3 levels is 11.
    let app = TestApp::new(pool.clone()).await;
    let token = root(&app).await;
    let high = chain(&app, &token, "H", 8).await;
    let subtree = chain(&app, &token, "S", 3).await;

    let deep = patch(
        &app,
        &token,
        subtree[0],
        json!({ "parent_id": high[7], "version": 1 }),
    )
    .await;
    let fits = patch(
        &app,
        &token,
        subtree[0],
        json!({ "parent_id": high[6], "version": 1 }),
    )
    .await;

    assert_eq!(code_of(deep).await, conflict("limit_reached"));
    assert_eq!(fits.status(), StatusCode::OK);
}

#[sqlx::test]
async fn a_division_edit_is_refused_when_it_breaks_a_rule(pool: PgPool) {
    // OR2, OR3, OR8, OR9, AB2.
    let app = TestApp::new(pool.clone()).await;
    let token = root(&app).await;
    let a = create(&app, &token, "A", None).await;
    let b = create(&app, &token, "B", None).await;
    create(&app, &token, "Umum", Some(a)).await;
    let other = create(&app, &token, "Umum", None).await;
    let hidden = create(&app, &token, "Lama", None).await;
    assert_eq!(hide(&app, &token, hidden).await.status(), StatusCode::OK);
    let system = system_id(&pool).await;
    let not_found = (StatusCode::NOT_FOUND, "not_found".to_owned());

    let cases = [
        (
            b,
            json!({ "name": "C", "version": 9 }),
            conflict("stale_version"),
        ),
        (
            b,
            json!({ "name": "a", "version": 1 }),
            conflict("name_taken"),
        ),
        (
            other,
            json!({ "parent_id": a, "version": 1 }),
            conflict("name_taken"),
        ),
        (
            b,
            json!({ "parent_id": hidden, "version": 1 }),
            conflict("inactive"),
        ),
        (
            b,
            json!({ "parent_id": system, "version": 1 }),
            conflict("system_record"),
        ),
        (
            system,
            json!({ "name": "C", "version": 1 }),
            conflict("system_record"),
        ),
        (
            b,
            json!({ "parent_id": Uuid::now_v7(), "version": 1 }),
            not_found.clone(),
        ),
        (
            Uuid::now_v7(),
            json!({ "name": "C", "version": 1 }),
            not_found,
        ),
    ];
    for (id, body, expected) in cases {
        let res = patch(&app, &token, id, body.clone()).await;
        assert_eq!(code_of(res).await, expected, "{body}");
    }
    for body in [
        json!({ "version": 1 }),
        json!({ "name": "  ", "version": 1 }),
        json!({ "name": "C" }),
        json!({ "name": "C", "version": 0 }),
    ] {
        let res = patch(&app, &token, b, body.clone()).await;
        assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    }
    assert_eq!(row(&pool, b).await, (None, "B".into(), "active".into(), 1));
}

#[sqlx::test]
async fn a_division_is_hidden_and_shown_again_with_a_reason(pool: PgPool) {
    // OR3, OR10, AC5.
    let app = TestApp::new(pool.clone()).await;
    let token = root(&app).await;
    let a = create(&app, &token, "A", None).await;
    app.seed_role("A", "Proctor").await;

    let hidden = hide(&app, &token, a).await;

    assert_eq!(hidden.status(), StatusCode::OK);
    let body = body_json(hidden).await;
    assert_eq!(
        (&body["status"], &body["version"]),
        (&json!("inactive"), &json!(2))
    );
    assert_eq!(
        code_of(hide(&app, &token, a).await).await,
        conflict("invalid_state")
    );
    let shown = show(&app, &token, a).await;
    assert_eq!(body_json(shown).await["status"], "active");
    assert_eq!(
        code_of(show(&app, &token, a).await).await,
        conflict("invalid_state")
    );
    for (action, status) in [("division_hide", "inactive"), ("division_show", "active")] {
        let audit = audit_rows(&app, &format!("admin_accounts.{action}")).await;
        assert_eq!(audit.len(), 1, "{action}");
        assert_eq!(audit[0]["reason"], WHY);
        assert_eq!(audit[0]["after"]["status"], status);
    }
}

#[sqlx::test]
async fn a_hide_needs_no_active_sub_division_and_no_account(pool: PgPool) {
    // OR3, AC4.
    let app = TestApp::new(pool.clone()).await;
    let token = root(&app).await;
    let top = create(&app, &token, "Top", None).await;
    let sub = create(&app, &token, "Sub", Some(top)).await;
    let used = app.seed_admin("holder@example.com", false, &[]).await;
    let held: Uuid = sqlx::query_scalar(
        "SELECT r.division_id FROM admin_roles r JOIN admin_accounts a ON a.role_id = r.id
          WHERE a.id = $1",
    )
    .bind(used)
    .fetch_one(&pool)
    .await
    .unwrap();

    assert_eq!(
        code_of(hide(&app, &token, top).await).await,
        conflict("has_children")
    );
    assert_eq!(
        code_of(hide(&app, &token, held).await).await,
        conflict("has_accounts")
    );
    assert_eq!(row(&pool, top).await.2, "active");
    assert_eq!(hide(&app, &token, sub).await.status(), StatusCode::OK);
    // A hidden sub-Division no longer blocks the hide.
    assert_eq!(hide(&app, &token, top).await.status(), StatusCode::OK);
    assert_eq!(
        code_of(show(&app, &token, sub).await).await,
        conflict("inactive")
    );
}

#[sqlx::test]
async fn a_hide_or_show_needs_a_reason_and_a_normal_division(pool: PgPool) {
    // OR3, OR8, AB2.
    let app = TestApp::new(pool.clone()).await;
    let token = root(&app).await;
    let a = create(&app, &token, "A", None).await;
    let system = system_id(&pool).await;

    let blank = app
        .post_json(
            &format!("{}/hide", uri(a)),
            Some(&token),
            &json!({ "reason": "    " }),
        )
        .await;

    assert_eq!(blank.status(), StatusCode::UNPROCESSABLE_ENTITY);
    for res in [
        hide(&app, &token, system).await,
        show(&app, &token, system).await,
        app.delete(&uri(system), Some(&token)).await,
    ] {
        assert_eq!(code_of(res).await, conflict("system_record"));
    }
    let missing = hide(&app, &token, Uuid::now_v7()).await;
    assert_eq!(missing.status(), StatusCode::NOT_FOUND);
    assert_eq!(row(&pool, a).await.2, "active");
}

#[sqlx::test]
async fn a_division_is_deleted_only_without_sub_division_and_role(pool: PgPool) {
    // OR4, OR10.
    let app = TestApp::new(pool.clone()).await;
    let token = root(&app).await;
    let top = create(&app, &token, "Top", None).await;
    let sub = create(&app, &token, "Sub", Some(top)).await;
    app.seed_role("Exam", "Proctor").await;
    let with_role: Uuid = sqlx::query_scalar("SELECT id FROM admin_divisions WHERE name = 'Exam'")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(hide(&app, &token, sub).await.status(), StatusCode::OK);

    for id in [top, with_role] {
        let res = app.delete(&uri(id), Some(&token)).await;
        assert_eq!(code_of(res).await, conflict("in_use"));
    }
    let gone = app.delete(&uri(sub), Some(&token)).await;

    assert_eq!(gone.status(), StatusCode::NO_CONTENT);
    let again = app.delete(&uri(sub), Some(&token)).await;
    assert_eq!(again.status(), StatusCode::NOT_FOUND);
    let audit = audit_rows(&app, "admin_accounts.division_delete").await;
    assert_eq!(audit.len(), 1);
    assert_eq!(
        audit[0]["before"],
        json!({ "name": "Sub", "parent_id": top, "status": "inactive" })
    );
    assert_eq!(count(&pool).await, 2);
}
