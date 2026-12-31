//! The Lembaga: create, list, switch, profile, and the gate of a tenant route (docs/modules/lembaga/).

use std::time::Duration;

use axum::{
    body::Body,
    http::{Method, Request, StatusCode, header},
    response::Response,
};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::common::{ADMIN_PASSWORD, PORTAL_BFF_SECRET, TestApp, body_json};

const EXPECTED: &str = "x-expected-tenant";

#[expect(
    clippy::unwrap_used,
    reason = "test helper: a failed step must abort the test"
)]
async fn call(
    app: &TestApp,
    (method, uri): (Method, &str),
    token: &str,
    header: Option<(&str, String)>,
    body: Option<&Value>,
) -> Response {
    let mut request = Request::builder()
        .method(method)
        .uri(uri)
        .header(header::AUTHORIZATION, format!("Bearer {token}"));
    if let Some((name, value)) = header {
        request = request.header(name, value);
    }
    let body = match body {
        Some(body) => {
            request = request.header(header::CONTENT_TYPE, "application/json");
            Body::from(body.to_string())
        }
        None => Body::empty(),
    };
    app.send(request.body(body).unwrap()).await
}

fn new_tenant(name: &str) -> Value {
    json!({ "name": name, "kind": "course", "city_code": "35.78" })
}

async fn create_with_key(app: &TestApp, token: &str, key: Uuid, body: &Value) -> Response {
    let header = Some(("idempotency-key", key.to_string()));
    call(
        app,
        (Method::POST, "/portal/tenants"),
        token,
        header,
        Some(body),
    )
    .await
}

#[expect(
    clippy::unwrap_used,
    reason = "test helper: a failed step must abort the test"
)]
async fn create(app: &TestApp, token: &str, name: &str) -> Uuid {
    let response = create_with_key(app, token, Uuid::now_v7(), &new_tenant(name)).await;
    assert_eq!(response.status(), StatusCode::CREATED, "create {name}");
    id_of(&body_json(response).await["id"]).unwrap()
}

fn id_of(value: &Value) -> Option<Uuid> {
    value.as_str().and_then(|text| Uuid::parse_str(text).ok())
}

async fn account(app: &TestApp, email: &str) -> (Uuid, String) {
    let id = app.seed_portal_account(email, true).await;
    (id, app.portal_token(id).await)
}

async fn read_tenant(app: &TestApp, token: &str, expected: Uuid) -> Response {
    let header = Some((EXPECTED, expected.to_string()));
    call(app, (Method::GET, "/portal/tenant"), token, header, None).await
}

async fn edit(app: &TestApp, token: &str, tenant: Uuid, body: &Value) -> Response {
    let header = Some((EXPECTED, tenant.to_string()));
    call(
        app,
        (Method::PATCH, "/portal/tenant"),
        token,
        header,
        Some(body),
    )
    .await
}

fn profile(name: &str, version: i64) -> Value {
    json!({ "name": name, "kind": "school", "city_code": "31.71", "version": version })
}

async fn switch(app: &TestApp, token: &str, tenant: Uuid) -> Response {
    let body = json!({ "tenant_id": tenant });
    app.put_json("/portal/me/active-tenant", Some(token), &body)
        .await
}

/// A real sign-in: `portal_token` inserts a session without the steps of a login.
#[expect(
    clippy::unwrap_used,
    reason = "test helper: a failed step must abort the test"
)]
async fn sign_in(app: &TestApp, email: &str) -> String {
    let body = json!({ "email": email, "password": ADMIN_PASSWORD });
    let request = Request::post("/portal/auth/login")
        .header(header::CONTENT_TYPE, "application/json")
        .header("x-bff-secret", PORTAL_BFF_SECRET)
        .header("x-client-ip", "203.0.113.9")
        .body(Body::from(body.to_string()))
        .unwrap();
    let response = app.send(request).await;
    assert_eq!(response.status(), StatusCode::OK);
    body_json(response).await["token"]
        .as_str()
        .unwrap()
        .to_owned()
}

async fn my_tenants(app: &TestApp, token: &str) -> Value {
    let response = app.get("/portal/me/tenants", Some(token)).await;
    assert_eq!(response.status(), StatusCode::OK);
    body_json(response).await
}

async fn expect_code(response: Response, status: StatusCode, code: &str) {
    assert_eq!(response.status(), status);
    assert_eq!(body_json(response).await["code"], code);
}

/// A member with `roles` that no endpoint of this slice can give yet.
#[expect(
    clippy::unwrap_used,
    reason = "test helper: a failed step must abort the test"
)]
async fn seed_member(pool: &PgPool, tenant: Uuid, account: Uuid, roles: &[&str]) {
    sqlx::query(
        "INSERT INTO portal_members (tenant_id, id, account_id, roles) VALUES ($1, $2, $3, $4)",
    )
    .bind(tenant)
    .bind(Uuid::now_v7())
    .bind(account)
    .bind(roles)
    .execute(pool)
    .await
    .unwrap();
}

#[expect(
    clippy::unwrap_used,
    reason = "test helper: a failed step must abort the test"
)]
async fn close(pool: &PgPool, tenant: Uuid) {
    sqlx::query("UPDATE tenants SET closed_at = now() WHERE id = $1")
        .bind(tenant)
        .execute(pool)
        .await
        .unwrap();
}

#[sqlx::test]
async fn a_new_lembaga_is_active_and_its_creator_is_pemilik(pool: PgPool) {
    // AC1.
    let app = TestApp::new(pool).await;
    let (_, budi) = account(&app, "budi@example.test").await;

    let response =
        create_with_key(&app, &budi, Uuid::now_v7(), &new_tenant("  Bimbel Cerdas ")).await;

    assert_eq!(response.status(), StatusCode::CREATED);
    let created = body_json(response).await;
    assert_eq!(created["name"], "Bimbel Cerdas");
    assert_eq!(created["city"], "Kota Surabaya");
    assert_eq!(created["roles"], json!(["owner"]));
    assert_eq!(created["version"], 1);
    let list = my_tenants(&app, &budi).await;
    assert_eq!(list["items"][0]["id"], created["id"]);
    assert_eq!(list["items"][0]["status"], "open");
    assert_eq!(list["items"][0]["delete_after"], Value::Null);
    assert_eq!(list["active"]["id"], created["id"]);
    assert_eq!(
        list["active"]["permissions"],
        json!([
            "tenants:write",
            "tenants:close",
            "members:read",
            "members:write",
            "members:admin"
        ])
    );
    assert_eq!(
        app.count(
            "SELECT count(*) FROM audit_logs WHERE action = 'portal_tenants.create'
                AND tenant_id = entity_id AND payload::text NOT LIKE '%Cerdas%'"
        )
        .await,
        1
    );
}

#[sqlx::test]
async fn a_replayed_create_makes_one_lembaga(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (_, budi) = account(&app, "budi@example.test").await;
    let key = Uuid::now_v7();

    let first = body_json(create_with_key(&app, &budi, key, &new_tenant("Satu")).await).await;
    let second = create_with_key(&app, &budi, key, &new_tenant("Satu")).await;
    let other = create_with_key(&app, &budi, key, &new_tenant("Dua")).await;

    assert_eq!(second.status(), StatusCode::CREATED);
    assert_eq!(body_json(second).await, first);
    expect_code(
        other,
        StatusCode::UNPROCESSABLE_ENTITY,
        "idempotency_key_reused",
    )
    .await;
    assert_eq!(app.count("SELECT count(*) FROM tenants").await, 1);
}

#[sqlx::test]
async fn a_fourth_lembaga_is_refused_also_when_one_is_closed(pool: PgPool) {
    // AC2, BR2.
    let app = TestApp::new(pool.clone()).await;
    let (_, budi) = account(&app, "budi@example.test").await;
    let first = create(&app, &budi, "Satu").await;
    create(&app, &budi, "Dua").await;
    create(&app, &budi, "Tiga").await;
    close(&pool, first).await;

    let fourth = create_with_key(&app, &budi, Uuid::now_v7(), &new_tenant("Empat")).await;

    expect_code(fourth, StatusCode::CONFLICT, "owner_limit").await;
    assert_eq!(app.count("SELECT count(*) FROM tenants").await, 3);
}

#[sqlx::test]
async fn parallel_requests_keep_both_limits(pool: PgPool) {
    // AB7, the half of BR2. T5 adds the invitation half.
    let app = TestApp::new(pool).await;
    let (_, budi) = account(&app, "budi@example.test").await;
    create(&app, &budi, "Satu").await;
    create(&app, &budi, "Dua").await;
    let body = new_tenant("Balapan");

    let (a, b, c, d) = tokio::join!(
        create_with_key(&app, &budi, Uuid::now_v7(), &body),
        create_with_key(&app, &budi, Uuid::now_v7(), &body),
        create_with_key(&app, &budi, Uuid::now_v7(), &body),
        create_with_key(&app, &budi, Uuid::now_v7(), &body),
    );

    let created = [&a, &b, &c, &d]
        .iter()
        .filter(|r| r.status() == StatusCode::CREATED)
        .count();
    assert_eq!(created, 1);
    assert_eq!(app.count("SELECT count(*) FROM tenants").await, 3);
}

#[sqlx::test]
async fn a_create_checks_its_input(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (_, budi) = account(&app, "budi@example.test").await;

    for body in [
        json!({ "name": "  ab  ", "kind": "course", "city_code": "35.78" }),
        json!({ "name": "a".repeat(101), "kind": "course", "city_code": "35.78" }),
        json!({ "name": "Bimbel", "kind": "course", "city_code": "99.99" }),
        json!({ "name": "Bimbel", "kind": "gym", "city_code": "35.78" }),
    ] {
        let response = create_with_key(&app, &budi, Uuid::now_v7(), &body).await;
        assert!(response.status().is_client_error(), "{body}");
    }
    let unknown = json!({ "name": "Bimbel", "kind": "course", "city_code": "35.78", "id": "x" });
    let response = create_with_key(&app, &budi, Uuid::now_v7(), &unknown).await;
    assert!(response.status().is_client_error());
    let keyless = app
        .post_json("/portal/tenants", Some(&budi), &new_tenant("Bimbel"))
        .await;
    assert_eq!(keyless.status(), StatusCode::BAD_REQUEST);
    assert_eq!(app.count("SELECT count(*) FROM tenants").await, 0);
}

#[sqlx::test]
async fn every_route_needs_a_session(pool: PgPool) {
    let app = TestApp::new(pool).await;

    for (method, uri) in [
        (Method::POST, "/portal/tenants"),
        (Method::GET, "/portal/me/tenants"),
        (Method::PUT, "/portal/me/active-tenant"),
        (Method::GET, "/portal/tenant"),
        (Method::PATCH, "/portal/tenant"),
        (Method::GET, "/portal/regions/options"),
    ] {
        let response = call(&app, (method.clone(), uri), "not-a-token", None, None).await;
        assert_eq!(
            response.status(),
            StatusCode::UNAUTHORIZED,
            "{method} {uri}"
        );
    }
}

#[sqlx::test]
async fn two_lembaga_can_share_a_name_and_stay_apart(pool: PgPool) {
    // AC3, BR3, BR22.
    let app = TestApp::new(pool).await;
    let (_, budi) = account(&app, "budi@example.test").await;
    let (_, sari) = account(&app, "sari@example.test").await;

    let of_budi = create(&app, &budi, "SMAN 5 Surabaya").await;
    let of_sari = create(&app, &sari, "SMAN 5 Surabaya").await;

    let list = my_tenants(&app, &sari).await;
    assert_eq!(list["items"].as_array().map(Vec::len), Some(1));
    assert_eq!(list["items"][0]["id"], json!(of_sari));
    expect_code(
        switch(&app, &sari, of_budi).await,
        StatusCode::NOT_FOUND,
        "not_a_member",
    )
    .await;
}

#[sqlx::test]
async fn another_tenant_is_404_and_invisible(pool: PgPool) {
    // AB1: the session of a member of B names A, as after a removal from A.
    let app = TestApp::new(pool.clone()).await;
    let (_, budi) = account(&app, "budi@example.test").await;
    let (sari_id, sari) = account(&app, "sari@example.test").await;
    let of_budi = create(&app, &budi, "Milik Budi").await;
    create(&app, &sari, "Milik Sari").await;
    sqlx::query("UPDATE portal_sessions SET active_tenant_id = $2 WHERE account_id = $1")
        .bind(sari_id)
        .bind(of_budi)
        .execute(&pool)
        .await
        .unwrap();

    expect_code(
        read_tenant(&app, &sari, of_budi).await,
        StatusCode::NOT_FOUND,
        "not_a_member",
    )
    .await;
    let write = edit(&app, &sari, of_budi, &profile("Diambil", 1)).await;
    expect_code(write, StatusCode::NOT_FOUND, "not_a_member").await;
    assert_eq!(my_tenants(&app, &sari).await["active"], Value::Null);
    assert_eq!(
        app.count("SELECT count(*) FROM tenants WHERE name = 'Milik Budi' AND version = 1")
            .await,
        1
    );
}

#[sqlx::test]
async fn a_tenant_in_the_request_never_selects_one(pool: PgPool) {
    // AB2.
    let app = TestApp::new(pool).await;
    let (_, budi) = account(&app, "budi@example.test").await;
    let (_, sari) = account(&app, "sari@example.test").await;
    let of_budi = create(&app, &budi, "Milik Budi").await;
    let of_sari = create(&app, &sari, "Milik Sari").await;

    // The header only refuses; a query is ignored; an extra body field is refused.
    let header = read_tenant(&app, &sari, of_budi).await;
    expect_code(header, StatusCode::CONFLICT, "tenant_changed").await;
    let uri = format!("/portal/tenant?tenant_id={of_budi}");
    let expected = Some((EXPECTED, of_sari.to_string()));
    let query = call(&app, (Method::GET, &uri), &sari, expected, None).await;
    assert_eq!(body_json(query).await["id"], json!(of_sari));
    let mut body = profile("Baru", 1);
    body["tenant_id"] = json!(of_budi);
    assert!(
        edit(&app, &sari, of_sari, &body)
            .await
            .status()
            .is_client_error()
    );
}

#[sqlx::test]
async fn a_tenant_route_needs_an_active_lembaga_and_the_header(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (_, budi) = account(&app, "budi@example.test").await;

    let none = read_tenant(&app, &budi, Uuid::now_v7()).await;
    expect_code(none, StatusCode::CONFLICT, "no_active_tenant").await;
    create(&app, &budi, "Bimbel Cerdas").await;
    let missing = app.get("/portal/tenant", Some(&budi)).await;
    assert_eq!(missing.status(), StatusCode::BAD_REQUEST);
    let garbled = Some((EXPECTED, "abc".to_owned()));
    let garbled = call(&app, (Method::GET, "/portal/tenant"), &budi, garbled, None).await;
    assert_eq!(garbled.status(), StatusCode::BAD_REQUEST);
}

#[sqlx::test]
async fn a_request_for_another_active_tenant_is_refused(pool: PgPool) {
    // AB12: the second tab still shows the first Lembaga.
    let app = TestApp::new(pool).await;
    let (_, budi) = account(&app, "budi@example.test").await;
    let first = create(&app, &budi, "Pertama").await;
    create(&app, &budi, "Kedua").await;

    let stale = edit(&app, &budi, first, &profile("Salah Tab", 1)).await;

    expect_code(stale, StatusCode::CONFLICT, "tenant_changed").await;
    assert_eq!(
        app.count("SELECT count(*) FROM tenants WHERE version = 1")
            .await,
        2
    );
}

#[sqlx::test]
async fn a_switch_holds_for_the_next_sign_in(pool: PgPool) {
    // AC13, BR15.
    let app = TestApp::new(pool).await;
    let (_, budi) = account(&app, "budi@example.test").await;
    let first = create(&app, &budi, "Pertama").await;
    create(&app, &budi, "Kedua").await;

    let response = switch(&app, &budi, first).await;

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    let shown = body_json(read_tenant(&app, &budi, first).await).await;
    assert_eq!(shown["name"], "Pertama");
    let next = sign_in(&app, "budi@example.test").await;
    assert_eq!(my_tenants(&app, &next).await["active"]["id"], json!(first));
    assert_eq!(
        app.count("SELECT count(*) FROM audit_logs WHERE action = 'portal_tenants.switch'")
            .await,
        1
    );
}

#[sqlx::test]
async fn a_removed_member_loses_access_at_once(pool: PgPool) {
    // AB10, BR16.
    let app = TestApp::new(pool.clone()).await;
    let (_, budi) = account(&app, "budi@example.test").await;
    let (sari_id, sari) = account(&app, "sari@example.test").await;
    let tenant = create(&app, &budi, "Bimbel Cerdas").await;
    seed_member(&pool, tenant, sari_id, &["admin"]).await;
    assert_eq!(
        switch(&app, &sari, tenant).await.status(),
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        read_tenant(&app, &sari, tenant).await.status(),
        StatusCode::OK
    );

    sqlx::query("DELETE FROM portal_members WHERE account_id = $1")
        .bind(sari_id)
        .execute(&pool)
        .await
        .unwrap();

    expect_code(
        read_tenant(&app, &sari, tenant).await,
        StatusCode::NOT_FOUND,
        "not_a_member",
    )
    .await;
    let write = edit(&app, &sari, tenant, &profile("Lama", 1)).await;
    expect_code(write, StatusCode::NOT_FOUND, "not_a_member").await;
}

#[sqlx::test]
async fn an_edit_needs_tenants_write(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (_, budi) = account(&app, "budi@example.test").await;
    let (sari_id, sari) = account(&app, "sari@example.test").await;
    let tenant = create(&app, &budi, "Bimbel Cerdas").await;
    seed_member(&pool, tenant, sari_id, &["teacher", "proctor", "operator"]).await;
    switch(&app, &sari, tenant).await;

    let read = read_tenant(&app, &sari, tenant).await;
    let write = edit(&app, &sari, tenant, &profile("Diubah", 1)).await;

    assert_eq!(read.status(), StatusCode::OK);
    assert_eq!(write.status(), StatusCode::FORBIDDEN);
}

#[sqlx::test]
async fn the_second_edit_from_the_same_read_is_refused(pool: PgPool) {
    // AC17, BR19, BR24.
    let app = TestApp::new(pool).await;
    let (_, budi) = account(&app, "budi@example.test").await;
    let tenant = create(&app, &budi, "Bimbel Cerdas").await;

    let first = edit(&app, &budi, tenant, &profile("Bimbel Pintar", 1)).await;
    let second = edit(&app, &budi, tenant, &profile("Bimbel Lain", 1)).await;

    assert_eq!(first.status(), StatusCode::OK);
    let saved = body_json(first).await;
    assert_eq!(saved["version"], 2);
    assert_eq!(saved["kind"], "school");
    assert_eq!(saved["city"], "Kota Administrasi Jakarta Pusat");
    expect_code(second, StatusCode::CONFLICT, "stale_version").await;
    assert_eq!(
        app.count(
            "SELECT count(*) FROM audit_logs WHERE action = 'portal_tenants.update'
                AND tenant_id IS NOT NULL AND payload::text NOT LIKE '%Bimbel%'"
        )
        .await,
        1
    );
    let unknown = json!({ "name": "Bimbel", "kind": "school", "city_code": "99.99", "version": 2 });
    let response = edit(&app, &budi, tenant, &unknown).await;
    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test]
async fn a_close_beats_an_edit_that_waits(pool: PgPool) {
    // N3: the edit passed the gate, then waits for the row lock that a close holds.
    let app = TestApp::new(pool.clone()).await;
    let (_, budi) = account(&app, "budi@example.test").await;
    let tenant = create(&app, &budi, "Bimbel Cerdas").await;
    let mut other = pool.begin().await.unwrap();
    sqlx::query("UPDATE tenants SET closed_at = now() WHERE id = $1")
        .bind(tenant)
        .execute(&mut *other)
        .await
        .unwrap();
    let body = profile("Terlambat", 1);
    let action = async {
        let waiting = "SELECT count(*) FROM pg_stat_activity
                        WHERE wait_event_type = 'Lock' AND datname = current_database()";
        while sqlx::query_scalar::<_, i64>(waiting)
            .fetch_one(&pool)
            .await
            .unwrap()
            == 0
        {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        other.commit().await.unwrap();
    };

    let (response, ()) = tokio::time::timeout(Duration::from_secs(20), async {
        tokio::join!(edit(&app, &budi, tenant, &body), action)
    })
    .await
    .unwrap();

    expect_code(response, StatusCode::NOT_FOUND, "not_a_member").await;
    assert_eq!(
        app.count("SELECT count(*) FROM tenants WHERE version = 1")
            .await,
        1
    );
}

#[sqlx::test]
async fn a_closed_lembaga_shows_to_its_pemilik_only(pool: PgPool) {
    // BR20, BR21.
    let app = TestApp::new(pool.clone()).await;
    let (_, budi) = account(&app, "budi@example.test").await;
    let (sari_id, sari) = account(&app, "sari@example.test").await;
    let tenant = create(&app, &budi, "Bimbel Cerdas").await;
    seed_member(&pool, tenant, sari_id, &["admin"]).await;
    close(&pool, tenant).await;

    let of_budi = my_tenants(&app, &budi).await;
    let of_sari = my_tenants(&app, &sari).await;

    assert_eq!(of_budi["items"][0]["status"], "closed");
    assert!(of_budi["items"][0]["delete_after"].is_string());
    assert_eq!(of_budi["active"], Value::Null);
    assert_eq!(of_sari["items"], json!([]));
    expect_code(
        switch(&app, &budi, tenant).await,
        StatusCode::NOT_FOUND,
        "not_a_member",
    )
    .await;
    expect_code(
        read_tenant(&app, &budi, tenant).await,
        StatusCode::NOT_FOUND,
        "not_a_member",
    )
    .await;
}

#[sqlx::test]
async fn region_options_search_by_name(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let (_, budi) = account(&app, "budi@example.test").await;

    let found = app
        .get("/portal/regions/options?q=surabaya", Some(&budi))
        .await;
    let all = app.get("/portal/regions/options", Some(&budi)).await;
    let long = format!("/portal/regions/options?q={}", "a".repeat(101));
    let long = app.get(&long, Some(&budi)).await;

    assert_eq!(found.status(), StatusCode::OK);
    assert_eq!(
        body_json(found).await["items"],
        json!([{ "id": "35.78", "label": "Kota Surabaya", "hint": "Jawa Timur" }])
    );
    assert_eq!(
        body_json(all).await["items"].as_array().map(Vec::len),
        Some(20)
    );
    assert_eq!(long.status(), StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test]
async fn a_sign_in_does_not_wait_for_a_write_of_the_last_lembaga(pool: PgPool) {
    // data.md → Data rules: the lock of a write stops no key lock, so the foreign key of a new
    // session passes. The test trigger holds the edit after it took the lock of the Lembaga.
    let app = TestApp::new(pool.clone()).await;
    let (_, budi) = account(&app, "budi@example.test").await;
    let tenant = create(&app, &budi, "Bimbel Cerdas").await;
    sqlx::raw_sql(
        "CREATE FUNCTION hold_tenant_write() RETURNS trigger LANGUAGE plpgsql AS $$
         BEGIN PERFORM pg_advisory_xact_lock(4711); RETURN NEW; END $$;
         CREATE TRIGGER hold_tenant_write BEFORE UPDATE ON tenants
             FOR EACH ROW EXECUTE FUNCTION hold_tenant_write();",
    )
    .execute(&pool)
    .await
    .unwrap();
    let mut holder = pool.begin().await.unwrap();
    sqlx::query("SELECT pg_advisory_xact_lock(4711)")
        .execute(&mut *holder)
        .await
        .unwrap();
    let body = profile("Bimbel Pintar", 1);
    let sign_in_while_held = async {
        let waiting = "SELECT count(*) FROM pg_stat_activity
                        WHERE wait_event_type = 'Lock' AND datname = current_database()";
        while sqlx::query_scalar::<_, i64>(waiting)
            .fetch_one(&pool)
            .await
            .unwrap()
            == 0
        {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        let token = tokio::time::timeout(
            Duration::from_secs(5),
            sign_in(&app, "budi@example.test"),
        )
        .await;
        holder.commit().await.unwrap();
        token
    };

    let (write, signed_in) = tokio::time::timeout(Duration::from_secs(20), async {
        tokio::join!(edit(&app, &budi, tenant, &body), sign_in_while_held)
    })
    .await
    .unwrap();

    assert!(signed_in.is_ok(), "the sign-in waited for the write");
    assert_eq!(write.status(), StatusCode::OK);
}
