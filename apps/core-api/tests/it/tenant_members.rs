//! The members of a Lembaga: list, roles, remove, and leave (docs/modules/lembaga/).

// clippy's allow-unwrap-in-tests covers #[test] fns, not these helpers.
#![expect(
    clippy::unwrap_used,
    reason = "test helpers: a setup failure must abort the test"
)]

use std::time::Duration;

use axum::http::{Method, StatusCode};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use futures::future::join_all;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::common::{
    TestApp, body_json, count_statements,
    tenants::{
        account, call, create, expect_code, in_tenant, my_tenants, refresh_sessions, seed_member,
        sign_in, switch, wait_for_a_blocked_statement,
    },
};

const MEMBERS: &str = "/portal/tenant/members";
const LEAVE: &str = "/portal/tenant/leave";

fn roles_uri(member: Uuid) -> String {
    format!("{MEMBERS}/{member}/roles")
}

fn remove_uri(member: Uuid) -> String {
    format!("{MEMBERS}/{member}/remove")
}

/// An account with a name, a member of `tenant` with `roles`, with `tenant` active.
struct Person {
    account: Uuid,
    member: Uuid,
    token: String,
}

async fn person(app: &TestApp, pool: &PgPool, tenant: Uuid, name: &str, roles: &[&str]) -> Person {
    let email = format!("{}@example.test", name.to_lowercase());
    let (account, token) = account(app, &email).await;
    sqlx::query("UPDATE portal_accounts SET name = $2 WHERE id = $1")
        .bind(account)
        .bind(name)
        .execute(pool)
        .await
        .unwrap();
    let member = seed_member(pool, tenant, account, roles).await;
    assert_eq!(
        switch(app, &token, tenant).await.status(),
        StatusCode::NO_CONTENT
    );
    Person {
        account,
        member,
        token,
    }
}

/// A Lembaga "Bimbel Cerdas" whose Pemilik is budi.
async fn lembaga(app: &TestApp, pool: &PgPool) -> (Uuid, Person) {
    let (account, token) = account(app, "budi@example.test").await;
    sqlx::query("UPDATE portal_accounts SET name = 'budi' WHERE id = $1")
        .bind(account)
        .execute(pool)
        .await
        .unwrap();
    let tenant = create(app, &token, "Bimbel Cerdas").await;
    let member = sqlx::query_scalar("SELECT id FROM portal_members WHERE account_id = $1")
        .bind(account)
        .fetch_one(pool)
        .await
        .unwrap();
    let budi = Person {
        account,
        member,
        token,
    };
    (tenant, budi)
}

async fn members(app: &TestApp, token: &str, tenant: Uuid, query: &str) -> Value {
    let uri = format!("{MEMBERS}{query}");
    let response = in_tenant(app, (Method::GET, &uri), token, tenant, None).await;
    assert_eq!(response.status(), StatusCode::OK, "list {query}");
    body_json(response).await
}

fn names(list: &Value) -> Vec<String> {
    list["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["name"].as_str().unwrap().to_owned())
        .collect()
}

fn change(roles: &[&str], version: i64) -> Value {
    json!({ "roles": roles, "reason": "Tugas baru semester ini", "version": version })
}

fn reason() -> Value {
    json!({ "reason": "Sudah tidak mengajar" })
}

async fn put_roles(
    app: &TestApp,
    token: &str,
    tenant: Uuid,
    member: Uuid,
    body: &Value,
) -> axum::response::Response {
    in_tenant(
        app,
        (Method::PUT, &roles_uri(member)),
        token,
        tenant,
        Some(body),
    )
    .await
}

async fn remove(
    app: &TestApp,
    token: &str,
    tenant: Uuid,
    member: Uuid,
    body: &Value,
) -> axum::response::Response {
    in_tenant(
        app,
        (Method::POST, &remove_uri(member)),
        token,
        tenant,
        Some(body),
    )
    .await
}

async fn leave(app: &TestApp, token: &str, tenant: Uuid) -> axum::response::Response {
    in_tenant(app, (Method::POST, LEAVE), token, tenant, None).await
}

async fn owners(app: &TestApp) -> i64 {
    app.count("SELECT count(*) FROM portal_members WHERE 'owner' = ANY (roles)")
        .await
}

/// An open invitation of `inviter` in `tenant`.
async fn invitation(pool: &PgPool, tenant: Uuid, inviter: Uuid, email: &str, roles: &[&str]) {
    sqlx::query(
        "INSERT INTO portal_invitations (tenant_id, id, email, roles, invited_by, expires_at)
         VALUES ($1, $2, $3, $4, $5, now() + interval '7 days')",
    )
    .bind(tenant)
    .bind(Uuid::now_v7())
    .bind(email)
    .bind(roles)
    .bind(inviter)
    .execute(pool)
    .await
    .unwrap();
}

async fn open_invitation_emails(pool: &PgPool) -> Vec<String> {
    sqlx::query_scalar("SELECT email FROM portal_invitations WHERE status = 'open' ORDER BY email")
        .fetch_all(pool)
        .await
        .unwrap()
}

#[sqlx::test]
async fn the_member_list_shows_name_email_and_roles(pool: PgPool) {
    // AC7, BR17.
    let app = TestApp::new(pool.clone()).await;
    let (tenant, budi) = lembaga(&app, &pool).await;
    let sari = person(&app, &pool, tenant, "sari", &["teacher", "proctor"]).await;
    let dewi = person(&app, &pool, tenant, "dewi", &["admin"]).await;

    let list = members(&app, &budi.token, tenant, "").await;
    let of_admin = members(&app, &dewi.token, tenant, "").await;

    assert_eq!(names(&list), ["budi", "dewi", "sari"].map(str::to_owned));
    let item = &list["items"][2];
    assert_eq!(item["id"], json!(sari.member));
    assert_eq!(item["email"], "sari@example.test");
    assert_eq!(item["roles"], json!(["teacher", "proctor"]));
    assert_eq!(item["version"], 1);
    assert!(item["joined_at"].is_string());
    assert_eq!(list["next_cursor"], Value::Null);
    assert_eq!(names(&of_admin), names(&list));
    let uri = MEMBERS;
    let denied = in_tenant(&app, (Method::GET, uri), &sari.token, tenant, None).await;
    assert_eq!(denied.status(), StatusCode::FORBIDDEN);
}

#[sqlx::test]
async fn the_member_list_sorts_filters_and_pages(pool: PgPool) {
    // D10, FD04.
    let app = TestApp::new(pool.clone()).await;
    let (tenant, budi) = lembaga(&app, &pool).await;
    for (name, roles) in [("Cici", "teacher"), ("ani", "teacher"), ("dewi", "proctor")] {
        person(&app, &pool, tenant, name, &[roles]).await;
    }

    let mut seen = Vec::new();
    let mut query = "?limit=3".to_owned();
    loop {
        let page = members(&app, &budi.token, tenant, &query).await;
        seen.extend(names(&page));
        let Some(cursor) = page["next_cursor"].as_str() else {
            break;
        };
        query = format!("?limit=3&cursor={cursor}");
    }
    assert_eq!(seen, ["ani", "budi", "Cici", "dewi"].map(str::to_owned));
    let joined = members(&app, &budi.token, tenant, "?sort=-joined_at&limit=1").await;
    assert_eq!(names(&joined), ["dewi".to_owned()]);
    let second = joined["next_cursor"].as_str().unwrap();
    let next = format!("?sort=-joined_at&limit=1&cursor={second}");
    assert_eq!(
        names(&members(&app, &budi.token, tenant, &next).await),
        ["ani".to_owned()]
    );
    let teachers = members(&app, &budi.token, tenant, "?role=teacher").await;
    assert_eq!(names(&teachers), ["ani", "Cici"].map(str::to_owned));
    for bad in [
        "?sort=email",
        "?role=boss",
        "?limit=0",
        "?limit=101",
        "?cursor=abc",
        "?tenant_id=1",
    ] {
        let uri = format!("{MEMBERS}{bad}");
        let response = in_tenant(&app, (Method::GET, &uri), &budi.token, tenant, None).await;
        assert!(response.status().is_client_error(), "{bad}");
    }
}

#[sqlx::test]
async fn every_member_route_needs_a_session(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let id = Uuid::now_v7();

    for (method, uri) in [
        (Method::GET, MEMBERS.to_owned()),
        (Method::PUT, roles_uri(id)),
        (Method::POST, remove_uri(id)),
        (Method::POST, LEAVE.to_owned()),
    ] {
        let response = call(&app, (method.clone(), &uri), "not-a-token", &[], None).await;
        assert_eq!(
            response.status(),
            StatusCode::UNAUTHORIZED,
            "{method} {uri}"
        );
    }
}

#[sqlx::test]
async fn a_member_without_rights_cannot_change_the_members(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (tenant, budi) = lembaga(&app, &pool).await;
    let sari = person(&app, &pool, tenant, "sari", &["operator"]).await;

    let roles = put_roles(
        &app,
        &sari.token,
        tenant,
        budi.member,
        &change(&["teacher"], 1),
    )
    .await;
    let removal = remove(&app, &sari.token, tenant, budi.member, &reason()).await;

    assert_eq!(roles.status(), StatusCode::FORBIDDEN);
    assert_eq!(removal.status(), StatusCode::FORBIDDEN);
    assert_eq!(owners(&app).await, 1);
}

#[sqlx::test]
async fn an_admin_cannot_give_or_reach_a_high_role(pool: PgPool) {
    // AB3, AC9, BR5.
    let app = TestApp::new(pool.clone()).await;
    let (tenant, budi) = lembaga(&app, &pool).await;
    let dewi = person(&app, &pool, tenant, "dewi", &["admin"]).await;
    let other = person(&app, &pool, tenant, "other", &["admin"]).await;
    let sari = person(&app, &pool, tenant, "sari", &["teacher"]).await;

    for (target, body) in [
        (dewi.member, change(&["admin", "owner"], 1)),
        (sari.member, change(&["admin"], 1)),
        (other.member, change(&["teacher"], 1)),
        (budi.member, change(&["teacher"], 1)),
    ] {
        let response = put_roles(&app, &dewi.token, tenant, target, &body).await;
        assert_eq!(response.status(), StatusCode::FORBIDDEN, "{body}");
    }
    for target in [budi.member, other.member] {
        let response = remove(&app, &dewi.token, tenant, target, &reason()).await;
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
    }
    assert_eq!(
        app.count("SELECT count(*) FROM portal_members WHERE version = 1")
            .await,
        4
    );
    // The low roles are inside the reach of an Admin Lembaga.
    let body = change(&["operator", "proctor"], 1);
    let done = put_roles(&app, &dewi.token, tenant, sari.member, &body).await;
    assert_eq!(done.status(), StatusCode::OK);
    let saved = body_json(done).await;
    assert_eq!(saved["roles"], json!(["operator", "proctor"]));
    assert_eq!(saved["version"], 2);
    let gone = remove(&app, &dewi.token, tenant, sari.member, &reason()).await;
    assert_eq!(gone.status(), StatusCode::NO_CONTENT);
}

#[sqlx::test]
async fn a_role_change_writes_one_audit_row_without_email(pool: PgPool) {
    // AC22, BR23, BR25.
    let app = TestApp::new(pool.clone()).await;
    let (tenant, budi) = lembaga(&app, &pool).await;
    let sari = person(&app, &pool, tenant, "sari", &["teacher"]).await;

    let done = put_roles(
        &app,
        &budi.token,
        tenant,
        sari.member,
        &change(&["admin"], 1),
    )
    .await;

    assert_eq!(done.status(), StatusCode::OK);
    assert_eq!(
        app.count("SELECT count(*) FROM audit_logs WHERE action = 'portal_tenants.member_roles'")
            .await,
        1
    );
    let payload: Value = sqlx::query_scalar(
        "SELECT payload FROM audit_logs WHERE action = 'portal_tenants.member_roles'
           AND actor_id = $1 AND entity_id = $2 AND tenant_id = $3",
    )
    .bind(budi.account)
    .bind(sari.member)
    .bind(tenant)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(payload["before"], json!(["teacher"]));
    assert_eq!(payload["after"], json!(["admin"]));
    assert_eq!(payload["account_id"], json!(sari.account));
    assert_eq!(payload["reason"], "Tugas baru semester ini");
    assert!(!payload.to_string().contains("sari@"), "{payload}");
}

#[sqlx::test]
async fn a_role_change_checks_its_input(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (tenant, budi) = lembaga(&app, &pool).await;
    let sari = person(&app, &pool, tenant, "sari", &["teacher"]).await;

    for body in [
        change(&[], 1),
        change(&["teacher", "teacher"], 1),
        change(&["boss"], 1),
        json!({ "roles": ["teacher"], "version": 1 }),
        json!({ "roles": ["teacher"], "reason": "    ab   ", "version": 1 }),
        json!({ "roles": ["teacher"], "reason": "a".repeat(501), "version": 1 }),
        json!({ "roles": ["teacher"], "reason": "Alasan baik" }),
    ] {
        let response = put_roles(&app, &budi.token, tenant, sari.member, &body).await;
        assert!(response.status().is_client_error(), "{body}");
    }
    let stale = put_roles(
        &app,
        &budi.token,
        tenant,
        sari.member,
        &change(&["admin"], 7),
    )
    .await;
    expect_code(stale, StatusCode::CONFLICT, "stale_version").await;
    let unknown = put_roles(
        &app,
        &budi.token,
        tenant,
        Uuid::now_v7(),
        &change(&["admin"], 1),
    )
    .await;
    expect_code(unknown, StatusCode::NOT_FOUND, "not_found").await;
    assert_eq!(
        app.count("SELECT count(*) FROM portal_members WHERE version = 1")
            .await,
        2
    );
}

#[sqlx::test]
async fn a_removal_without_a_reason_is_refused(pool: PgPool) {
    // AC21, BR25.
    let app = TestApp::new(pool.clone()).await;
    let (tenant, budi) = lembaga(&app, &pool).await;
    let sari = person(&app, &pool, tenant, "sari", &["teacher"]).await;

    for body in [json!({}), json!({ "reason": "abcd" })] {
        let response = remove(&app, &budi.token, tenant, sari.member, &body).await;
        assert!(response.status().is_client_error(), "{body}");
    }
    assert_eq!(app.count("SELECT count(*) FROM portal_members").await, 2);
}

#[sqlx::test]
async fn a_member_of_another_lembaga_is_not_found(pool: PgPool) {
    // T10, AB1.
    let app = TestApp::new(pool.clone()).await;
    let (tenant, budi) = lembaga(&app, &pool).await;
    let (_, other) = account(&app, "other@example.test").await;
    let of_other = create(&app, &other, "Lain").await;
    let victim = person(&app, &pool, of_other, "korban", &["teacher"]).await;

    let roles = put_roles(
        &app,
        &budi.token,
        tenant,
        victim.member,
        &change(&["admin"], 1),
    )
    .await;
    expect_code(roles, StatusCode::NOT_FOUND, "not_found").await;
    let gone = remove(&app, &budi.token, tenant, victim.member, &reason()).await;
    expect_code(gone, StatusCode::NOT_FOUND, "not_found").await;
    assert!(!names(&members(&app, &budi.token, tenant, "").await).contains(&"korban".to_owned()));
}

#[sqlx::test]
async fn an_owner_role_takes_a_seat_and_the_fourth_is_refused(pool: PgPool) {
    // BR2.
    let app = TestApp::new(pool.clone()).await;
    let (tenant, budi) = lembaga(&app, &pool).await;
    let sari = person(&app, &pool, tenant, "sari", &["teacher"]).await;
    for name in ["Satu", "Dua", "Tiga"] {
        create(&app, &sari.token, name).await;
    }
    assert_eq!(
        switch(&app, &sari.token, tenant).await.status(),
        StatusCode::NO_CONTENT
    );
    let dewi = person(&app, &pool, tenant, "dewi", &["teacher"]).await;

    let full = put_roles(
        &app,
        &budi.token,
        tenant,
        sari.member,
        &change(&["owner"], 1),
    )
    .await;
    let free = put_roles(
        &app,
        &budi.token,
        tenant,
        dewi.member,
        &change(&["owner"], 1),
    )
    .await;

    expect_code(full, StatusCode::CONFLICT, "owner_limit").await;
    assert_eq!(free.status(), StatusCode::OK);
    let seats: Option<i16> =
        sqlx::query_scalar("SELECT owner_slot FROM portal_members WHERE id = $1")
            .bind(dewi.member)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(seats, Some(1));
}

#[sqlx::test]
async fn the_last_pemilik_cannot_leave_or_give_up_the_role(pool: PgPool) {
    // AC10, BR6, BR18.
    let app = TestApp::new(pool.clone()).await;
    let (tenant, budi) = lembaga(&app, &pool).await;

    expect_code(
        leave(&app, &budi.token, tenant).await,
        StatusCode::CONFLICT,
        "last_owner",
    )
    .await;
    let down = put_roles(
        &app,
        &budi.token,
        tenant,
        budi.member,
        &change(&["admin"], 1),
    )
    .await;
    expect_code(down, StatusCode::CONFLICT, "last_owner").await;
    assert_eq!(owners(&app).await, 1);
    // With a second Pemilik both work.
    let sari = person(&app, &pool, tenant, "sari", &["owner"]).await;
    let down = put_roles(
        &app,
        &sari.token,
        tenant,
        budi.member,
        &change(&["admin"], 1),
    )
    .await;
    assert_eq!(down.status(), StatusCode::OK);
    let slot: Option<i16> =
        sqlx::query_scalar("SELECT owner_slot FROM portal_members WHERE id = $1")
            .bind(budi.member)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(slot, None);
}

#[sqlx::test]
async fn nobody_removes_the_own_membership(pool: PgPool) {
    // S14.
    let app = TestApp::new(pool.clone()).await;
    let (tenant, budi) = lembaga(&app, &pool).await;
    person(&app, &pool, tenant, "sari", &["owner"]).await;

    let own = remove(&app, &budi.token, tenant, budi.member, &reason()).await;

    expect_code(own, StatusCode::CONFLICT, "own_membership").await;
    assert_eq!(owners(&app).await, 2);
}

#[sqlx::test]
async fn a_removed_member_loses_the_lembaga_and_every_pointer(pool: PgPool) {
    // AC12, AB10, BR16.
    let app = TestApp::new(pool.clone()).await;
    let (tenant, budi) = lembaga(&app, &pool).await;
    let sari = person(&app, &pool, tenant, "sari", &["admin"]).await;
    let second_session = sign_in(&app, "sari@example.test").await;

    let response = remove(&app, &budi.token, tenant, sari.member, &reason()).await;

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    let read = in_tenant(
        &app,
        (Method::GET, "/portal/tenant"),
        &sari.token,
        tenant,
        None,
    )
    .await;
    expect_code(read, StatusCode::CONFLICT, "no_active_tenant").await;
    assert_eq!(
        my_tenants(&app, &second_session).await["active"],
        Value::Null
    );
    assert_eq!(
        app.count("SELECT count(*) FROM portal_sessions WHERE active_tenant_id IS NOT NULL")
            .await,
        1,
        "the session of budi stays"
    );
    assert_eq!(
        app.count("SELECT count(*) FROM portal_accounts WHERE last_tenant_id IS NOT NULL")
            .await,
        1
    );
    let reason: Value = sqlx::query_scalar(
        "SELECT payload FROM audit_logs WHERE action = 'portal_tenants.member_remove'
           AND entity_id = $1",
    )
    .bind(sari.member)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(reason["reason"], "Sudah tidak mengajar");
}

#[sqlx::test]
async fn a_member_leaves(pool: PgPool) {
    // BR18.
    let app = TestApp::new(pool.clone()).await;
    let (tenant, _) = lembaga(&app, &pool).await;
    let sari = person(&app, &pool, tenant, "sari", &["teacher"]).await;

    let response = leave(&app, &sari.token, tenant).await;

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    assert_eq!(my_tenants(&app, &sari.token).await["items"], json!([]));
    assert_eq!(
        app.count("SELECT count(*) FROM audit_logs WHERE action = 'portal_tenants.member_leave'")
            .await,
        1
    );
    // Without an active Lembaga a replay is refused and changes nothing.
    let replay = leave(&app, &sari.token, tenant).await;
    expect_code(replay, StatusCode::CONFLICT, "no_active_tenant").await;
}

#[sqlx::test]
async fn an_inviter_who_loses_the_right_loses_the_open_invitations(pool: PgPool) {
    // BR14.
    let app = TestApp::new(pool.clone()).await;
    let (tenant, budi) = lembaga(&app, &pool).await;
    let owner2 = person(&app, &pool, tenant, "owner2", &["owner"]).await;
    let admin = person(&app, &pool, tenant, "admin", &["admin"]).await;
    let leaver = person(&app, &pool, tenant, "leaver", &["admin"]).await;
    let removed = person(&app, &pool, tenant, "removed", &["admin"]).await;
    for (inviter, email, roles) in [
        (owner2.account, "o-high@x.test", &["admin"][..]),
        (owner2.account, "o-low@x.test", &["teacher"][..]),
        (admin.account, "a-low@x.test", &["teacher"][..]),
        (leaver.account, "l@x.test", &["teacher"][..]),
        (removed.account, "r@x.test", &["teacher"][..]),
        (budi.account, "b@x.test", &["admin"][..]),
    ] {
        invitation(&pool, tenant, inviter, email, roles).await;
    }

    // Pemilik to Admin Lembaga: the high invitation ends, the low one stays.
    let down = change(&["admin"], 1);
    assert_eq!(
        put_roles(&app, &budi.token, tenant, owner2.member, &down)
            .await
            .status(),
        StatusCode::OK
    );
    // Admin Lembaga to Pengajar: every invitation ends.
    let out = change(&["teacher"], 1);
    assert_eq!(
        put_roles(&app, &budi.token, tenant, admin.member, &out)
            .await
            .status(),
        StatusCode::OK
    );
    assert_eq!(
        leave(&app, &leaver.token, tenant).await.status(),
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        remove(&app, &budi.token, tenant, removed.member, &reason())
            .await
            .status(),
        StatusCode::NO_CONTENT
    );

    assert_eq!(
        open_invitation_emails(&pool).await,
        ["b@x.test", "o-low@x.test"].map(str::to_owned)
    );
    assert_eq!(
        app.count(
            "SELECT count(*) FROM portal_invitations WHERE status = 'withdrawn' AND ended_at IS NOT NULL"
        )
        .await,
        4
    );
    assert_eq!(
        app.count("SELECT count(*) FROM audit_logs WHERE payload ? 'withdrawn_invitation_ids'")
            .await,
        4
    );
}

/// One call wins. A later call finds no membership, no active Lembaga, or the last Pemilik.
fn assert_one_won(responses: &[axum::response::Response]) {
    let won = responses
        .iter()
        .filter(|r| r.status() == StatusCode::NO_CONTENT)
        .count();
    assert_eq!(won, 1);
    for response in responses {
        let status = response.status();
        assert!(
            [
                StatusCode::NO_CONTENT,
                StatusCode::CONFLICT,
                StatusCode::NOT_FOUND
            ]
            .contains(&status),
            "{status}"
        );
    }
}

#[sqlx::test]
async fn two_owners_cannot_leave_together(pool: PgPool) {
    // AB5, BR6: one stays.
    let app = TestApp::new(pool.clone()).await;
    let (tenant, budi) = lembaga(&app, &pool).await;
    let sari = person(&app, &pool, tenant, "sari", &["owner"]).await;

    let responses = tokio::time::timeout(
        Duration::from_secs(20),
        join_all((0..10).map(|n| {
            let token = if n % 2 == 0 { &budi.token } else { &sari.token };
            leave(&app, token, tenant)
        })),
    )
    .await
    .unwrap();

    assert_one_won(&responses);
    assert_eq!(owners(&app).await, 1);
}

#[sqlx::test]
async fn two_owners_cannot_remove_each_other(pool: PgPool) {
    // AB5: the loser reads the own membership after the lock and finds none.
    let app = TestApp::new(pool.clone()).await;
    let (tenant, budi) = lembaga(&app, &pool).await;
    let sari = person(&app, &pool, tenant, "sari", &["owner"]).await;

    let why = reason();
    let responses = tokio::time::timeout(
        Duration::from_secs(20),
        join_all((0..10).map(|n| {
            let (token, target) = if n % 2 == 0 {
                (&budi.token, sari.member)
            } else {
                (&sari.token, budi.member)
            };
            remove(&app, token, tenant, target, &why)
        })),
    )
    .await
    .unwrap();

    assert_one_won(&responses);
    assert_eq!(owners(&app).await, 1);
}

#[sqlx::test]
async fn a_change_reads_the_rights_again_after_the_lock(pool: PgPool) {
    // N3: the request passed the gate, then waits while the rights of the caller go away.
    let app = TestApp::new(pool.clone()).await;
    let (tenant, _) = lembaga(&app, &pool).await;
    let dewi = person(&app, &pool, tenant, "dewi", &["admin"]).await;
    let sari = person(&app, &pool, tenant, "sari", &["teacher"]).await;
    let mut other = pool.begin().await.unwrap();
    sqlx::query("SELECT 1 FROM tenants WHERE id = $1 FOR NO KEY UPDATE")
        .bind(tenant)
        .execute(&mut *other)
        .await
        .unwrap();
    sqlx::query("UPDATE portal_members SET roles = ARRAY['teacher'] WHERE id = $1")
        .bind(dewi.member)
        .execute(&mut *other)
        .await
        .unwrap();
    let body = change(&["proctor"], 1);
    let action = async {
        wait_for_a_blocked_statement(&pool).await;
        other.commit().await.unwrap();
    };

    let (response, ()) = tokio::time::timeout(Duration::from_secs(20), async {
        tokio::join!(
            put_roles(&app, &dewi.token, tenant, sari.member, &body),
            action
        )
    })
    .await
    .unwrap();

    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    assert_eq!(
        app.count("SELECT count(*) FROM portal_members WHERE 'proctor' = ANY (roles)")
            .await,
        0
    );
}

/// The statements of one request of each route, with `others` more members in the Lembaga.
async fn route_statement_counts(app: &TestApp, pool: &PgPool, others: usize) -> [usize; 4] {
    let (tenant, budi) = lembaga_named(app, pool, others).await;
    for n in 0..others {
        person(
            app,
            pool,
            tenant,
            &format!("extra{others}-{n}"),
            &["teacher"],
        )
        .await;
    }
    let target = person(app, pool, tenant, &format!("target{others}"), &["teacher"]).await;
    let leaver = person(app, pool, tenant, &format!("leaver{others}"), &["teacher"]).await;
    members(app, &budi.token, tenant, "").await; // warm-up
    refresh_sessions(pool).await;
    let (_, list) = count_statements(app, members(app, &budi.token, tenant, "?limit=100")).await;
    let body = change(&["proctor"], 1);
    let (changed, roles) = count_statements(
        app,
        put_roles(app, &budi.token, tenant, target.member, &body),
    )
    .await;
    assert_eq!(changed.status(), StatusCode::OK);
    let why = reason();
    let (removed, removal) =
        count_statements(app, remove(app, &budi.token, tenant, target.member, &why)).await;
    assert_eq!(removed.status(), StatusCode::NO_CONTENT);
    let (left, leaving) = count_statements(app, leave(app, &leaver.token, tenant)).await;
    assert_eq!(left.status(), StatusCode::NO_CONTENT);
    [list, roles, removal, leaving]
}

async fn lembaga_named(app: &TestApp, pool: &PgPool, n: usize) -> (Uuid, Person) {
    let email = format!("boss{n}@example.test");
    let (account, token) = account(app, &email).await;
    let tenant = create(app, &token, "Hitungan").await;
    let member = sqlx::query_scalar("SELECT id FROM portal_members WHERE account_id = $1")
        .bind(account)
        .fetch_one(pool)
        .await
        .unwrap();
    let boss = Person {
        account,
        member,
        token,
    };
    (tenant, boss)
}

#[sqlx::test]
async fn each_member_route_runs_the_same_statements_for_1_and_20_members(pool: PgPool) {
    // T09.
    let app = TestApp::with_one_connection(pool.clone()).await;

    let one = route_statement_counts(&app, &pool, 1).await;
    let twenty = route_statement_counts(&app, &pool, 20).await;

    assert_eq!(one, twenty);
}

#[sqlx::test]
async fn a_reason_with_a_control_character_is_refused(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (tenant, budi) = lembaga(&app, &pool).await;
    let sari = person(&app, &pool, tenant, "sari", &["teacher"]).await;
    let why = "alasan\0x";
    let roles = json!({ "roles": ["admin"], "reason": why, "version": 1 });

    let changed = put_roles(&app, &budi.token, tenant, sari.member, &roles).await;
    let removed = remove(
        &app,
        &budi.token,
        tenant,
        sari.member,
        &json!({ "reason": why }),
    )
    .await;

    assert_eq!(changed.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(removed.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(app.count("SELECT count(*) FROM portal_members").await, 2);
}

#[sqlx::test]
async fn a_reason_with_an_email_is_refused(pool: PgPool) {
    // BR23, S28: the audit row keeps the reason, so it must not hold an address.
    let app = TestApp::new(pool.clone()).await;
    let (tenant, budi) = lembaga(&app, &pool).await;
    let sari = person(&app, &pool, tenant, "sari", &["teacher"]).await;
    let why = "diminta siti@example.test";
    let roles = json!({ "roles": ["admin"], "reason": why, "version": 1 });

    let changed = put_roles(&app, &budi.token, tenant, sari.member, &roles).await;
    let removed = remove(
        &app,
        &budi.token,
        tenant,
        sari.member,
        &json!({ "reason": why }),
    )
    .await;

    for response in [changed, removed] {
        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(body_json(response).await["details"][0]["path"], "reason");
    }
    assert_eq!(app.count("SELECT count(*) FROM portal_members").await, 2);
}

#[sqlx::test]
async fn a_reason_may_hold_line_breaks_and_a_tab(pool: PgPool) {
    // The reason comes from a text area.
    let app = TestApp::new(pool.clone()).await;
    let (tenant, budi) = lembaga(&app, &pool).await;
    let sari = person(&app, &pool, tenant, "sari", &["teacher"]).await;
    let why = "Baris satu\r\nBaris dua\n\tbaris tiga";
    let roles = json!({ "roles": ["admin"], "reason": why, "version": 1 });

    let changed = put_roles(&app, &budi.token, tenant, sari.member, &roles).await;
    let removed = remove(
        &app,
        &budi.token,
        tenant,
        sari.member,
        &json!({ "reason": why }),
    )
    .await;

    assert_eq!(changed.status(), StatusCode::OK);
    assert_eq!(removed.status(), StatusCode::NO_CONTENT);
}

#[sqlx::test]
async fn a_member_cursor_with_a_control_character_is_refused(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (tenant, budi) = lembaga(&app, &pool).await;
    let json = json!({ "k": "name", "d": "a", "v": { "s": "a\0" }, "id": Uuid::nil() });
    let cursor = URL_SAFE_NO_PAD.encode(json.to_string());

    let uri = format!("{MEMBERS}?cursor={cursor}");
    let response = in_tenant(&app, (Method::GET, &uri), &budi.token, tenant, None).await;

    expect_code(response, StatusCode::BAD_REQUEST, "bad_request").await;
}
