//! The Lembaga: create, list, switch, profile, and the gate of a tenant route (docs/modules/lembaga/).

use std::time::Duration;

use axum::{
    http::{Method, StatusCode},
    response::Response,
};
use futures::future::join_all;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::common::{
    TestApp, body_json, count_statements,
    tenants::{
        EXPECTED, account, call, close, create, create_with_key, expect_code, my_tenants,
        new_tenant, refresh_sessions, seed_member, sign_in, switch,
    },
};

async fn read_tenant(app: &TestApp, token: &str, expected: Uuid) -> Response {
    let header = [(EXPECTED, expected.to_string())];
    call(app, (Method::GET, "/portal/tenant"), token, &header, None).await
}

async fn edit(app: &TestApp, token: &str, tenant: Uuid, body: &Value) -> Response {
    let header = [(EXPECTED, tenant.to_string())];
    call(
        app,
        (Method::PATCH, "/portal/tenant"),
        token,
        &header,
        Some(body),
    )
    .await
}

fn profile(name: &str, version: i64) -> Value {
    json!({ "name": name, "kind": "school", "city_code": "31.71", "version": version })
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
async fn parallel_creates_with_one_key_make_one_lembaga(pool: PgPool) {
    // T08, S11. A request that waits more than 1 s for the key may get `idempotency_in_progress`.
    let app = TestApp::new(pool).await;
    let (_, budi) = account(&app, "budi@example.test").await;
    let key = Uuid::now_v7();
    let body = new_tenant("Satu");

    let responses = join_all((0..10).map(|_| create_with_key(&app, &budi, key, &body))).await;

    let mut answers = Vec::new();
    for response in responses {
        if response.status() == StatusCode::CREATED {
            answers.push(body_json(response).await);
        } else {
            expect_code(response, StatusCode::CONFLICT, "idempotency_in_progress").await;
        }
    }
    assert!(!answers.is_empty());
    assert!(
        answers.iter().all(|answer| answer == &answers[0]),
        "{answers:?}"
    );
    assert_eq!(app.count("SELECT count(*) FROM tenants").await, 1);
    assert_eq!(app.count("SELECT count(*) FROM portal_members").await, 1);
    assert_eq!(
        app.count("SELECT count(*) FROM audit_logs WHERE action = 'portal_tenants.create'")
            .await,
        1
    );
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

    let responses =
        join_all((0..10).map(|_| create_with_key(&app, &budi, Uuid::now_v7(), &body))).await;

    let mut created = 0;
    for response in responses {
        if response.status() == StatusCode::CREATED {
            created += 1;
        } else {
            expect_code(response, StatusCode::CONFLICT, "owner_limit").await;
        }
    }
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
        json!({ "name": "Bimbel", "kind": "course", "city_code": "35.780" }),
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
        let response = call(&app, (method.clone(), uri), "not-a-token", &[], None).await;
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

    for (token, own, other) in [(&budi, of_budi, of_sari), (&sari, of_sari, of_budi)] {
        let list = my_tenants(&app, token).await;
        assert_eq!(list["items"].as_array().map(Vec::len), Some(1));
        assert_eq!(list["items"][0]["id"], json!(own));
        expect_code(
            switch(&app, token, other).await,
            StatusCode::NOT_FOUND,
            "not_a_member",
        )
        .await;
    }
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
    let expected = [(EXPECTED, of_sari.to_string())];
    let query = call(&app, (Method::GET, &uri), &sari, &expected, None).await;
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
    let garbled = [(EXPECTED, "abc".to_owned())];
    let garbled = call(&app, (Method::GET, "/portal/tenant"), &budi, &garbled, None).await;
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
        let token =
            tokio::time::timeout(Duration::from_secs(5), sign_in(&app, "budi@example.test")).await;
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

#[sqlx::test]
async fn a_name_with_a_control_character_is_refused(pool: PgPool) {
    // H02, A10: PostgreSQL refuses NUL in text, so the validation must.
    let app = TestApp::new(pool).await;
    let (_, budi) = account(&app, "budi@example.test").await;
    let tenant = create(&app, &budi, "Bimbel Cerdas").await;

    for name in [
        "abc\0def",
        "Bimbel\nCerdas",
        "Bimbel\rCerdas",
        "Bimbel\tCerdas",
        // Direction marks make a name read in another order on the invitation page.
        "Bimbel\u{202A}Cerdas",
        "Bimbel\u{202B}Cerdas",
        "Bimbel\u{202C}Cerdas",
        "Bimbel\u{202D}Cerdas",
        "Bimbel\u{202E}Cerdas",
        "Bimbel\u{2066}Cerdas",
        "Bimbel\u{2067}Cerdas",
        "Bimbel\u{2068}Cerdas",
        "Bimbel\u{2069}Cerdas",
        "Bimbel\u{200E}Cerdas",
        "Bimbel\u{200F}Cerdas",
    ] {
        let created = create_with_key(&app, &budi, Uuid::now_v7(), &new_tenant(name)).await;
        assert_eq!(
            created.status(),
            StatusCode::UNPROCESSABLE_ENTITY,
            "{name:?}"
        );
        let details = body_json(created).await;
        assert_eq!(details["details"][0]["path"], "name", "{name:?}");
        assert_eq!(details["details"][0]["code"], "control", "{name:?}");
        let edited = edit(&app, &budi, tenant, &profile(name, 1)).await;
        assert_eq!(
            edited.status(),
            StatusCode::UNPROCESSABLE_ENTITY,
            "{name:?}"
        );
    }
    assert_eq!(
        app.count("SELECT count(*) FROM tenants WHERE version = 1")
            .await,
        1
    );

    // An accent and an emoji joined with U+200D are ordinary text.
    for name in [
        "Bimbel Ren\u{e9}",
        "Bimbel \u{1F469}\u{200D}\u{1F3EB} Cerdas",
    ] {
        let created = create_with_key(&app, &budi, Uuid::now_v7(), &new_tenant(name)).await;
        assert_eq!(created.status(), StatusCode::CREATED, "{name:?}");
        assert_eq!(body_json(created).await["name"], name);
    }
}

/// Statements of the own list, the detail, the edit, the create, and the switch for an account with
/// `n` memberships in other Lembaga, whose own Lembaga has `n` other members.
async fn profile_statement_counts(app: &TestApp, pool: &PgPool, n: usize) -> [usize; 5] {
    let (account_id, token) = account(app, &format!("boss{n}@example.test")).await;
    for k in 0..n {
        let (_, other) = account(app, &format!("other{n}-{k}@example.test")).await;
        let elsewhere = create(app, &other, "Lain").await;
        seed_member(pool, elsewhere, account_id, &["teacher"]).await;
    }
    let tenant = create(app, &token, "Hitungan").await;
    for k in 0..n {
        let (member, _) = account(app, &format!("member{n}-{k}@example.test")).await;
        seed_member(pool, tenant, member, &["teacher"]).await;
    }
    let body = profile("Hitungan Baru", 1);
    my_tenants(app, &token).await; // warm-up
    read_tenant(app, &token, tenant).await;
    refresh_sessions(pool).await;

    let (list, listed) = count_statements(app, my_tenants(app, &token)).await;
    assert_eq!(list["items"].as_array().map(Vec::len), Some(n + 1));
    let (response, detail) = count_statements(app, read_tenant(app, &token, tenant)).await;
    assert_eq!(response.status(), StatusCode::OK);
    let (response, edited) = count_statements(app, edit(app, &token, tenant, &body)).await;
    assert_eq!(response.status(), StatusCode::OK);
    let key = Uuid::now_v7();
    let new = new_tenant("Kedua");
    let (response, created) = count_statements(app, create_with_key(app, &token, key, &new)).await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let (response, switched) = count_statements(app, switch(app, &token, tenant)).await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    [listed, detail, edited, created, switched]
}

#[sqlx::test]
async fn each_profile_route_runs_the_same_statements_for_1_and_20_rows(pool: PgPool) {
    // T09.
    let app = TestApp::with_one_connection(pool.clone()).await;

    let one = profile_statement_counts(&app, &pool, 1).await;
    let twenty = profile_statement_counts(&app, &pool, 20).await;

    assert_eq!(one, twenty);
}
