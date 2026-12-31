//! The invitations of a Lembaga: invite, list, resend, withdraw, the own ones, accept, and decline
//! (docs/modules/lembaga/).

// clippy's allow-unwrap-in-tests covers #[test] fns, not these helpers.
#![expect(
    clippy::unwrap_used,
    reason = "test helpers: a setup failure must abort the test"
)]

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
        account, call, create, create_with_key, expect_code, in_tenant, my_tenants, new_tenant,
        refresh_sessions, seed_member, sign_in, switch, wait_for_a_blocked_statement,
    },
};

const INVITATIONS: &str = "/portal/tenant/invitations";
const OWN: &str = "/portal/me/invitations";
const SARI: &str = "sari@example.test";

struct Owner {
    tenant: Uuid,
    token: String,
}

/// A Lembaga `name` whose Pemilik is `email`.
async fn lembaga(app: &TestApp, email: &str, name: &str) -> Owner {
    let (_, token) = account(app, email).await;
    let tenant = create(app, &token, name).await;
    Owner { tenant, token }
}

async fn budi(app: &TestApp) -> Owner {
    lembaga(app, "budi@example.test", "Bimbel Cerdas").await
}

/// Another member of the Lembaga with `roles`, with it active.
async fn member(
    app: &TestApp,
    pool: &PgPool,
    tenant: Uuid,
    email: &str,
    roles: &[&str],
) -> (Uuid, String) {
    let (account, token) = account(app, email).await;
    let member = seed_member(pool, tenant, account, roles).await;
    assert_eq!(
        switch(app, &token, tenant).await.status(),
        StatusCode::NO_CONTENT
    );
    (member, token)
}

async fn invite_keyed(
    app: &TestApp,
    (token, tenant): (&str, Uuid),
    key: Uuid,
    email: &str,
    roles: &[&str],
) -> Response {
    let headers = [
        ("x-expected-tenant", tenant.to_string()),
        ("idempotency-key", key.to_string()),
    ];
    let body = json!({ "email": email, "roles": roles });
    call(
        app,
        (Method::POST, INVITATIONS),
        token,
        &headers,
        Some(&body),
    )
    .await
}

async fn invite(app: &TestApp, owner: &Owner, email: &str, roles: &[&str]) -> Response {
    invite_keyed(
        app,
        (&owner.token, owner.tenant),
        Uuid::now_v7(),
        email,
        roles,
    )
    .await
}

/// An invitation that must succeed. Returns its id.
async fn invited(app: &TestApp, owner: &Owner, email: &str, roles: &[&str]) -> Uuid {
    let response = invite(app, owner, email, roles).await;
    assert_eq!(response.status(), StatusCode::CREATED, "invite {email}");
    Uuid::parse_str(body_json(response).await["id"].as_str().unwrap()).unwrap()
}

async fn resend(app: &TestApp, token: &str, tenant: Uuid, id: Uuid, key: Uuid) -> Response {
    let headers = [
        ("x-expected-tenant", tenant.to_string()),
        ("idempotency-key", key.to_string()),
    ];
    let uri = format!("{INVITATIONS}/{id}/resend");
    call(app, (Method::POST, &uri), token, &headers, None).await
}

async fn withdraw(app: &TestApp, token: &str, tenant: Uuid, id: Uuid) -> Response {
    let uri = format!("{INVITATIONS}/{id}/withdraw");
    in_tenant(app, (Method::POST, &uri), token, tenant, None).await
}

async fn accept(app: &TestApp, token: &str, id: Uuid) -> Response {
    let uri = format!("{OWN}/{id}/accept");
    app.post_json(&uri, Some(token), &json!({})).await
}

async fn decline(app: &TestApp, token: &str, id: Uuid) -> Response {
    let uri = format!("{OWN}/{id}/decline");
    app.post_json(&uri, Some(token), &json!({})).await
}

async fn own(app: &TestApp, token: &str) -> Value {
    let response = app.get(OWN, Some(token)).await;
    assert_eq!(response.status(), StatusCode::OK);
    body_json(response).await
}

async fn expire(pool: &PgPool, id: Uuid) {
    sqlx::query(
        "UPDATE portal_invitations SET expires_at = now() - interval '1 day' WHERE id = $1",
    )
    .bind(id)
    .execute(pool)
    .await
    .unwrap();
}

async fn scalar_text(pool: &PgPool, sql: &'static str) -> Vec<String> {
    sqlx::query_scalar(sql).fetch_all(pool).await.unwrap()
}

async fn status_of(pool: &PgPool, id: Uuid) -> String {
    sqlx::query_scalar("SELECT status FROM portal_invitations WHERE id = $1")
        .bind(id)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// The sends of BR8 without their invitations.
async fn seed_sends(pool: &PgPool, tenant: Uuid, n: i32, age: &str) {
    sqlx::query(
        "INSERT INTO portal_invitation_sends (tenant_id, id, sent_at)
         SELECT $1, uuidv7(), now() - $3::interval FROM generate_series(1, $2)",
    )
    .bind(tenant)
    .bind(n)
    .bind(age)
    .execute(pool)
    .await
    .unwrap();
}

async fn member_count(app: &TestApp) -> i64 {
    app.count("SELECT count(*) FROM portal_members").await
}

#[sqlx::test]
async fn an_invitation_lists_and_queues_a_neutral_job(pool: PgPool) {
    // AC4, BR7, BR10: the job holds ids only.
    let app = TestApp::new(pool.clone()).await;
    let budi = budi(&app).await;

    let response = invite(&app, &budi, " Sari@Example.TEST ", &["teacher"]).await;

    assert_eq!(response.status(), StatusCode::CREATED);
    let created = body_json(response).await;
    assert_eq!(created["email"], SARI);
    assert_eq!(created["roles"], json!(["teacher"]));
    assert_eq!(created["inviter_name"], "Budi");
    assert!(created["expires_at"].is_string());
    let list = in_tenant(
        &app,
        (Method::GET, INVITATIONS),
        &budi.token,
        budi.tenant,
        None,
    )
    .await;
    assert_eq!(list.status(), StatusCode::OK);
    let list = body_json(list).await;
    assert_eq!(list["items"], json!([created]));
    assert_eq!(list["next_cursor"], Value::Null);
    let (queue, payload): (String, Value) =
        sqlx::query_as("SELECT queue, payload FROM outbox_jobs")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(queue, "portal_tenants.invitation_mail");
    assert_eq!(payload["invitation_id"], created["id"]);
    assert_eq!(payload["tenant_id"], json!(budi.tenant));
    assert_eq!(
        payload.as_object().map(serde_json::Map::len),
        Some(3),
        "{payload}"
    );
    assert_eq!(
        app.count("SELECT count(*) FROM portal_invitation_sends")
            .await,
        1
    );
    assert_eq!(
        app.count(
            "SELECT count(*) FROM audit_logs WHERE action = 'portal_tenants.invite'
               AND tenant_id IS NOT NULL AND payload::text NOT LIKE '%sari%'"
        )
        .await,
        1
    );
}

#[sqlx::test]
async fn a_replayed_invite_keeps_one_invitation(pool: PgPool) {
    // T08, S11.
    let app = TestApp::new(pool.clone()).await;
    let budi = budi(&app).await;
    let key = Uuid::now_v7();
    let send = |email: &'static str| {
        invite_keyed(&app, (&budi.token, budi.tenant), key, email, &["teacher"])
    };

    let first = body_json(send(SARI).await).await;
    let second = send(SARI).await;
    let other = send("dewi@example.test").await;

    assert_eq!(second.status(), StatusCode::CREATED);
    assert_eq!(body_json(second).await, first);
    expect_code(
        other,
        StatusCode::UNPROCESSABLE_ENTITY,
        "idempotency_key_reused",
    )
    .await;
    assert_eq!(
        app.count("SELECT count(*) FROM portal_invitations").await,
        1
    );
    assert_eq!(app.count("SELECT count(*) FROM outbox_jobs").await, 1);
}

/// Uses up the mail limit of the client address: a request without an address shares one bucket.
async fn use_up_the_address_limit(app: &TestApp, owner: &Owner) {
    // MAIL_IP_LIMIT is 60 an hour. The daily limit of BR8 answers first, so age the sends.
    for k in 0..60 {
        let response = invite(app, owner, &format!("fill{k}@example.test"), &["teacher"]).await;
        if response.status() == StatusCode::TOO_MANY_REQUESTS {
            assert_eq!(body_json(response).await["code"], "rate_limited", "{k}");
            return;
        }
        sqlx::query("UPDATE portal_invitation_sends SET sent_at = now() - interval '25 hours'")
            .execute(app.pool())
            .await
            .unwrap();
    }
}

#[sqlx::test]
async fn a_replay_passes_when_the_address_limit_is_used_up(pool: PgPool) {
    // S11, T08: a replay sends no mail, so it takes nothing from the limit of the address.
    let app = TestApp::new(pool.clone()).await;
    let budi = budi(&app).await;
    let (invite_key, resend_key) = (Uuid::now_v7(), Uuid::now_v7());
    let actor = (budi.token.as_str(), budi.tenant);
    let first = invite_keyed(&app, actor, invite_key, SARI, &["teacher"]).await;
    assert_eq!(first.status(), StatusCode::CREATED);
    let first = body_json(first).await;
    let id = Uuid::parse_str(first["id"].as_str().unwrap()).unwrap();
    let again = resend(&app, &budi.token, budi.tenant, id, resend_key).await;
    assert_eq!(again.status(), StatusCode::NO_CONTENT);
    use_up_the_address_limit(&app, &budi).await;

    let invite_replay = invite_keyed(&app, actor, invite_key, SARI, &["teacher"]).await;
    let resend_replay = resend(&app, &budi.token, budi.tenant, id, resend_key).await;

    assert_eq!(invite_replay.status(), StatusCode::CREATED);
    assert_eq!(body_json(invite_replay).await, first);
    assert_eq!(resend_replay.status(), StatusCode::NO_CONTENT);
    let new_invite = invite(&app, &budi, "new@example.test", &["teacher"]).await;
    let new_resend = resend(&app, &budi.token, budi.tenant, id, Uuid::now_v7()).await;
    for response in [new_invite, new_resend] {
        expect_code(response, StatusCode::TOO_MANY_REQUESTS, "rate_limited").await;
    }
}

#[sqlx::test]
async fn parallel_invites_with_one_key_keep_one_invitation(pool: PgPool) {
    // T08.
    let app = TestApp::new(pool.clone()).await;
    let budi = budi(&app).await;
    let key = Uuid::now_v7();

    let calls =
        (0..5).map(|_| invite_keyed(&app, (&budi.token, budi.tenant), key, SARI, &["teacher"]));
    let responses = join_all(calls).await;

    assert!(
        responses
            .iter()
            .all(|r| [StatusCode::CREATED, StatusCode::CONFLICT].contains(&r.status()))
    );
    assert_eq!(
        app.count("SELECT count(*) FROM portal_invitations").await,
        1
    );
    assert_eq!(app.count("SELECT count(*) FROM outbox_jobs").await, 1);
}

#[sqlx::test]
async fn the_same_key_in_another_lembaga_is_refused(pool: PgPool) {
    // README: the request hash holds the active Lembaga (S11).
    let app = TestApp::new(pool.clone()).await;
    let budi = budi(&app).await;
    let second = create(&app, &budi.token, "Kedua").await;
    let key = Uuid::now_v7();
    switch(&app, &budi.token, budi.tenant).await;
    let first = invite_keyed(&app, (&budi.token, budi.tenant), key, SARI, &["teacher"]).await;
    assert_eq!(first.status(), StatusCode::CREATED);
    switch(&app, &budi.token, second).await;

    let other = invite_keyed(&app, (&budi.token, second), key, SARI, &["teacher"]).await;

    expect_code(
        other,
        StatusCode::UNPROCESSABLE_ENTITY,
        "idempotency_key_reused",
    )
    .await;
    assert_eq!(
        app.count("SELECT count(*) FROM portal_invitations").await,
        1
    );
}

#[sqlx::test]
async fn every_invitation_route_needs_a_session(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let id = Uuid::now_v7();

    for (method, uri) in [
        (Method::GET, INVITATIONS.to_owned()),
        (Method::POST, INVITATIONS.to_owned()),
        (Method::POST, format!("{INVITATIONS}/{id}/resend")),
        (Method::POST, format!("{INVITATIONS}/{id}/withdraw")),
        (Method::GET, OWN.to_owned()),
        (Method::GET, format!("{OWN}/{id}")),
        (Method::POST, format!("{OWN}/{id}/accept")),
        (Method::POST, format!("{OWN}/{id}/decline")),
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
async fn a_member_without_rights_cannot_use_the_invitations(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let budi = budi(&app).await;
    let id = invited(&app, &budi, SARI, &["teacher"]).await;
    let (_, dewi) = member(&app, &pool, budi.tenant, "dewi@example.test", &["operator"]).await;

    let list = in_tenant(&app, (Method::GET, INVITATIONS), &dewi, budi.tenant, None).await;
    let new = invite_keyed(
        &app,
        (&dewi, budi.tenant),
        Uuid::now_v7(),
        "x@x.test",
        &["teacher"],
    )
    .await;
    let again = resend(&app, &dewi, budi.tenant, id, Uuid::now_v7()).await;
    let gone = withdraw(&app, &dewi, budi.tenant, id).await;

    for response in [list, new, again, gone] {
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
    }
}

#[sqlx::test]
async fn an_admin_cannot_invite_or_touch_a_high_role(pool: PgPool) {
    // AB3, BR5.
    let app = TestApp::new(pool.clone()).await;
    let budi = budi(&app).await;
    let (_, dewi) = member(&app, &pool, budi.tenant, "dewi@example.test", &["admin"]).await;
    let high = invited(&app, &budi, "high@example.test", &["admin"]).await;

    for roles in [&["owner"][..], &["admin"][..], &["teacher", "owner"][..]] {
        let response = invite_keyed(
            &app,
            (&dewi, budi.tenant),
            Uuid::now_v7(),
            "other@example.test",
            roles,
        )
        .await;
        assert_eq!(response.status(), StatusCode::FORBIDDEN, "{roles:?}");
    }
    let again = resend(&app, &dewi, budi.tenant, high, Uuid::now_v7()).await;
    let gone = withdraw(&app, &dewi, budi.tenant, high).await;
    let low = invite_keyed(
        &app,
        (&dewi, budi.tenant),
        Uuid::now_v7(),
        "low@example.test",
        &["proctor"],
    )
    .await;

    assert_eq!(again.status(), StatusCode::FORBIDDEN);
    assert_eq!(gone.status(), StatusCode::FORBIDDEN);
    assert_eq!(low.status(), StatusCode::CREATED);
    assert_eq!(status_of(&pool, high).await, "open");
}

#[sqlx::test]
async fn an_invite_checks_its_input(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let budi = budi(&app).await;

    for (email, roles) in [
        ("not-an-email", &["teacher"][..]),
        (SARI, &[][..]),
        (SARI, &["teacher", "teacher"][..]),
        (SARI, &["boss"][..]),
    ] {
        let response = invite(&app, &budi, email, roles).await;
        assert!(response.status().is_client_error(), "{email} {roles:?}");
    }
    let keyless = in_tenant(
        &app,
        (Method::POST, INVITATIONS),
        &budi.token,
        budi.tenant,
        Some(&json!({ "email": SARI, "roles": ["teacher"] })),
    )
    .await;
    assert_eq!(keyless.status(), StatusCode::BAD_REQUEST);
    assert_eq!(
        app.count("SELECT count(*) FROM portal_invitations").await,
        0
    );
}

#[sqlx::test]
async fn a_member_or_an_open_invitation_is_not_invited_again(pool: PgPool) {
    // AC20, BR9.
    let app = TestApp::new(pool.clone()).await;
    let budi = budi(&app).await;
    member(&app, &pool, budi.tenant, "dewi@example.test", &["teacher"]).await;
    let first = invited(&app, &budi, SARI, &["teacher"]).await;

    let member_email = invite(&app, &budi, "DEWI@example.test", &["teacher"]).await;
    let open = invite(&app, &budi, SARI, &["proctor"]).await;

    expect_code(member_email, StatusCode::CONFLICT, "already_member").await;
    expect_code(open, StatusCode::CONFLICT, "already_invited").await;
    // An expired one ends first, so a new one passes.
    expire(&pool, first).await;
    let again = invited(&app, &budi, SARI, &["proctor"]).await;
    assert_ne!(again, first);
    assert_eq!(status_of(&pool, first).await, "expired");
}

#[sqlx::test]
async fn an_invite_answers_the_same_for_every_email(pool: PgPool) {
    // AB8, BR9: an account and no account look the same.
    let app = TestApp::new(pool.clone()).await;
    let budi = budi(&app).await;
    app.seed_portal_account("known@example.test", true).await;

    let known = invite(&app, &budi, "known@example.test", &["teacher"]).await;
    let unknown = invite(&app, &budi, "nobody@example.test", &["teacher"]).await;

    assert_eq!(known.status(), StatusCode::CREATED);
    assert_eq!(unknown.status(), StatusCode::CREATED);
    // Each invitation has its own id, email, and time of expiry; every other value is equal.
    let mut known = body_json(known).await;
    let mut unknown = body_json(unknown).await;
    for answer in [&mut known, &mut unknown] {
        let answer = answer.as_object_mut().unwrap();
        for own in ["id", "email", "expires_at"] {
            assert!(answer.remove(own).is_some(), "{own}");
        }
    }
    assert_eq!(known, unknown);
}

#[sqlx::test]
async fn the_daily_limit_holds_with_the_time_to_wait(pool: PgPool) {
    // AC11, BR8.
    let app = TestApp::new(pool.clone()).await;
    let budi = budi(&app).await;
    let id = invited(&app, &budi, SARI, &["teacher"]).await;
    seed_sends(&pool, budi.tenant, 19, "1 hour").await;

    let invite = invite(&app, &budi, "x@example.test", &["teacher"]).await;
    let again = resend(&app, &budi.token, budi.tenant, id, Uuid::now_v7()).await;

    for response in [invite, again] {
        assert_eq!(response.status(), StatusCode::TOO_MANY_REQUESTS);
        let wait: u64 = response
            .headers()
            .get("retry-after")
            .and_then(|value| value.to_str().ok())
            .unwrap()
            .parse()
            .unwrap();
        assert!((60 * 60 * 22..=60 * 60 * 24).contains(&wait), "{wait}");
        assert_eq!(body_json(response).await["code"], "invitation_limit");
    }
    assert_eq!(
        app.count("SELECT count(*) FROM portal_invitations").await,
        1
    );
}

#[sqlx::test]
async fn parallel_requests_keep_the_invitation_limit(pool: PgPool) {
    // AB7, the half of BR8.
    let app = TestApp::new(pool.clone()).await;
    let budi = budi(&app).await;
    seed_sends(&pool, budi.tenant, 19, "1 hour").await;

    let (a, b, c, d) = tokio::join!(
        invite(&app, &budi, "a@example.test", &["teacher"]),
        invite(&app, &budi, "b@example.test", &["teacher"]),
        invite(&app, &budi, "c@example.test", &["teacher"]),
        invite(&app, &budi, "d@example.test", &["teacher"]),
    );

    let mut created = 0;
    for response in [a, b, c, d] {
        if response.status() == StatusCode::CREATED {
            created += 1;
        } else {
            expect_code(response, StatusCode::TOO_MANY_REQUESTS, "invitation_limit").await;
        }
    }
    assert_eq!(created, 1);
    assert_eq!(
        app.count("SELECT count(*) FROM portal_invitation_sends")
            .await,
        20
    );
}

#[sqlx::test]
async fn one_address_gets_a_bounded_number_of_mails(pool: PgPool) {
    // AB13: the second Lembaga within a minute still invites, but no mail leaves.
    let app = TestApp::new(pool.clone()).await;
    let budi = budi(&app).await;
    let dewi = lembaga(&app, "dewi@example.test", "Lain").await;

    let first = invite(&app, &budi, SARI, &["teacher"]).await;
    let second = invite(&app, &dewi, SARI, &["teacher"]).await;

    assert_eq!(first.status(), StatusCode::CREATED);
    assert_eq!(second.status(), StatusCode::CREATED);
    assert_eq!(app.count("SELECT count(*) FROM outbox_jobs").await, 1);
    assert_eq!(
        app.count("SELECT count(*) FROM portal_invitations").await,
        2
    );
}

#[sqlx::test]
async fn a_resend_gives_seven_new_days_and_one_mail(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let budi = budi(&app).await;
    let id = invited(&app, &budi, SARI, &["teacher"]).await;
    sqlx::query(
        "UPDATE portal_invitations SET expires_at = now() + interval '1 day' WHERE id = $1",
    )
    .bind(id)
    .execute(&pool)
    .await
    .unwrap();
    // The slot of the address is a minute old.
    sqlx::query("UPDATE portal_mail_requests SET last_sent_at = now() - interval '2 minutes'")
        .execute(&pool)
        .await
        .unwrap();
    let key = Uuid::now_v7();

    let first = resend(&app, &budi.token, budi.tenant, id, key).await;
    let replay = resend(&app, &budi.token, budi.tenant, id, key).await;

    assert_eq!(first.status(), StatusCode::NO_CONTENT);
    assert_eq!(replay.status(), StatusCode::NO_CONTENT);
    assert_eq!(app.count("SELECT count(*) FROM outbox_jobs").await, 2);
    assert_eq!(
        app.count(
            "SELECT count(*) FROM portal_invitations WHERE expires_at > now() + interval '6 days'"
        )
        .await,
        1
    );
    let unknown = resend(
        &app,
        &budi.token,
        budi.tenant,
        Uuid::now_v7(),
        Uuid::now_v7(),
    )
    .await;
    expect_code(unknown, StatusCode::NOT_FOUND, "not_found").await;
    expire(&pool, id).await;
    let ended = resend(&app, &budi.token, budi.tenant, id, Uuid::now_v7()).await;
    expect_code(ended, StatusCode::CONFLICT, "invitation_ended").await;
}

#[sqlx::test]
async fn a_withdrawn_or_declined_invitation_cannot_be_accepted(pool: PgPool) {
    // AC18, BR12.
    let app = TestApp::new(pool.clone()).await;
    let budi = budi(&app).await;
    let (_, sari) = account(&app, SARI).await;
    let (_, dewi) = account(&app, "dewi@example.test").await;
    let withdrawn = invited(&app, &budi, SARI, &["teacher"]).await;
    let declined = invited(&app, &budi, "dewi@example.test", &["teacher"]).await;

    let gone = withdraw(&app, &budi.token, budi.tenant, withdrawn).await;
    let refused = decline(&app, &dewi, declined).await;

    assert_eq!(gone.status(), StatusCode::NO_CONTENT);
    assert_eq!(refused.status(), StatusCode::NO_CONTENT);
    for (token, id) in [(&sari, withdrawn), (&dewi, declined)] {
        let response = accept(&app, token, id).await;
        expect_code(response, StatusCode::CONFLICT, "invitation_ended").await;
        let detail = app.get(&format!("{OWN}/{id}"), Some(token)).await;
        assert_eq!(detail.status(), StatusCode::NOT_FOUND);
    }
    let again = withdraw(&app, &budi.token, budi.tenant, withdrawn).await;
    expect_code(again, StatusCode::CONFLICT, "invitation_ended").await;
    let again = decline(&app, &dewi, declined).await;
    expect_code(again, StatusCode::CONFLICT, "invitation_ended").await;
    assert_eq!(member_count(&app).await, 1);
    assert_eq!(
        scalar_text(
            &pool,
            "SELECT action FROM audit_logs WHERE action IN
               ('portal_tenants.withdraw', 'portal_tenants.decline') ORDER BY action"
        )
        .await,
        ["portal_tenants.decline", "portal_tenants.withdraw"].map(str::to_owned)
    );
}

#[sqlx::test]
async fn a_new_account_sees_and_opens_the_invitation(pool: PgPool) {
    // AC5, AC6, BR11, BR13.
    let app = TestApp::new(pool.clone()).await;
    let budi = budi(&app).await;
    let id = invited(&app, &budi, SARI, &["teacher"]).await;
    let (_, sari) = account(&app, SARI).await;

    let list = own(&app, &sari).await;
    let detail = app.get(&format!("{OWN}/{id}"), Some(&sari)).await;

    assert_eq!(list["items"][0]["id"], json!(id));
    assert_eq!(list["items"][0]["tenant_name"], "Bimbel Cerdas");
    assert_eq!(list["items"][0]["roles"], json!(["teacher"]));
    assert!(list["items"][0]["expires_at"].is_string());
    assert_eq!(detail.status(), StatusCode::OK);
    let detail = body_json(detail).await;
    assert_eq!(detail["tenant_name"], "Bimbel Cerdas");
    assert_eq!(detail["kind"], "course");
    assert_eq!(detail["city"], "Kota Surabaya");
    assert_eq!(detail["inviter_name"], "Budi");
    assert_eq!(detail["roles"], json!(["teacher"]));
}

#[sqlx::test]
async fn an_accept_makes_a_member_and_the_lembaga_active(pool: PgPool) {
    // AC7, BR4, BR17.
    let app = TestApp::new(pool.clone()).await;
    let budi = budi(&app).await;
    let id = invited(&app, &budi, SARI, &["teacher"]).await;
    let (_, sari) = account(&app, SARI).await;

    let response = accept(&app, &sari, id).await;

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    let list = my_tenants(&app, &sari).await;
    assert_eq!(list["active"]["id"], json!(budi.tenant));
    assert_eq!(list["active"]["roles"], json!(["teacher"]));
    assert_eq!(list["active"]["permissions"], json!([]));
    let members = in_tenant(
        &app,
        (Method::GET, "/portal/tenant/members"),
        &sari,
        budi.tenant,
        None,
    )
    .await;
    assert_eq!(members.status(), StatusCode::FORBIDDEN);
    assert_eq!(status_of(&pool, id).await, "accepted");
    assert_eq!(own(&app, &sari).await["items"], json!([]));
    assert_eq!(
        app.count("SELECT count(*) FROM audit_logs WHERE action = 'portal_tenants.accept'")
            .await,
        1
    );
    let replay = accept(&app, &sari, id).await;
    expect_code(replay, StatusCode::CONFLICT, "invitation_ended").await;
}

#[sqlx::test]
async fn an_invitation_of_another_email_is_404(pool: PgPool) {
    // AB4, BR11.
    let app = TestApp::new(pool.clone()).await;
    let budi = budi(&app).await;
    let id = invited(&app, &budi, SARI, &["teacher"]).await;
    let (_, other) = account(&app, "other@example.test").await;

    let detail = app.get(&format!("{OWN}/{id}"), Some(&other)).await;
    let taken = accept(&app, &other, id).await;
    let refused = decline(&app, &other, id).await;

    for response in [detail, taken, refused] {
        expect_code(response, StatusCode::NOT_FOUND, "not_found").await;
    }
    assert_eq!(own(&app, &other).await["items"], json!([]));
    assert_eq!(status_of(&pool, id).await, "open");
    assert_eq!(member_count(&app).await, 1);
}

#[sqlx::test]
async fn an_old_invitation_gives_no_access(pool: PgPool) {
    // AC8, BR12.
    let app = TestApp::new(pool.clone()).await;
    let budi = budi(&app).await;
    let id = invited(&app, &budi, SARI, &["teacher"]).await;
    expire(&pool, id).await;
    let (_, sari) = account(&app, SARI).await;

    let response = accept(&app, &sari, id).await;
    let detail = app.get(&format!("{OWN}/{id}"), Some(&sari)).await;

    expect_code(response, StatusCode::CONFLICT, "invitation_ended").await;
    assert_eq!(detail.status(), StatusCode::NOT_FOUND);
    assert_eq!(own(&app, &sari).await["items"], json!([]));
    assert_eq!(member_count(&app).await, 1);
}

#[sqlx::test]
async fn the_invitation_of_a_removed_inviter_gives_no_access(pool: PgPool) {
    // AC19, BR14.
    let app = TestApp::new(pool.clone()).await;
    let budi = budi(&app).await;
    let (dewi_member, dewi) =
        member(&app, &pool, budi.tenant, "dewi@example.test", &["admin"]).await;
    let response = invite_keyed(
        &app,
        (&dewi, budi.tenant),
        Uuid::now_v7(),
        SARI,
        &["teacher"],
    )
    .await;
    let id = Uuid::parse_str(body_json(response).await["id"].as_str().unwrap()).unwrap();
    let uri = format!("/portal/tenant/members/{dewi_member}/remove");
    let reason = json!({ "reason": "Sudah keluar" });
    let removed = in_tenant(
        &app,
        (Method::POST, &uri),
        &budi.token,
        budi.tenant,
        Some(&reason),
    )
    .await;
    assert_eq!(removed.status(), StatusCode::NO_CONTENT);
    let (_, sari) = account(&app, SARI).await;

    let response = accept(&app, &sari, id).await;

    expect_code(response, StatusCode::CONFLICT, "invitation_ended").await;
}

#[sqlx::test]
async fn a_pemilik_invitation_needs_a_free_seat(pool: PgPool) {
    // BR2.
    let app = TestApp::new(pool.clone()).await;
    let budi = budi(&app).await;
    let id = invited(&app, &budi, SARI, &["owner"]).await;
    let (_, sari) = account(&app, SARI).await;
    for name in ["Satu", "Dua", "Tiga"] {
        create(&app, &sari, name).await;
    }

    let full = accept(&app, &sari, id).await;

    expect_code(full, StatusCode::CONFLICT, "owner_limit").await;
    assert_eq!(status_of(&pool, id).await, "open", "the offer stays");
    // A closed Lembaga keeps its seat until it is deleted (BR2).
    sqlx::query("UPDATE tenants SET closed_at = now() WHERE name = 'Dua'")
        .execute(&pool)
        .await
        .unwrap();
    let still = accept(&app, &sari, id).await;
    expect_code(still, StatusCode::CONFLICT, "owner_limit").await;
}

#[sqlx::test]
async fn an_accepted_pemilik_takes_a_seat(pool: PgPool) {
    // BR2.
    let app = TestApp::new(pool.clone()).await;
    let budi = budi(&app).await;
    let id = invited(&app, &budi, SARI, &["owner"]).await;
    let (sari_id, sari) = account(&app, SARI).await;
    create(&app, &sari, "Satu").await;

    let response = accept(&app, &sari, id).await;

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    let slots: Vec<i16> = sqlx::query_scalar(
        "SELECT owner_slot FROM portal_members WHERE account_id = $1 ORDER BY owner_slot",
    )
    .bind(sari_id)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(slots, [1, 2]);
}

#[sqlx::test]
async fn an_accept_of_a_member_ends_the_invitation(pool: PgPool) {
    // BR9: the account became a member after the invite.
    let app = TestApp::new(pool.clone()).await;
    let budi = budi(&app).await;
    let id = invited(&app, &budi, SARI, &["proctor"]).await;
    let (_, sari) = member(&app, &pool, budi.tenant, SARI, &["teacher"]).await;

    let response = accept(&app, &sari, id).await;

    expect_code(response, StatusCode::CONFLICT, "invitation_ended").await;
    assert_eq!(status_of(&pool, id).await, "withdrawn");
    assert_eq!(member_count(&app).await, 2);
}

#[sqlx::test]
async fn parallel_accepts_make_one_member(pool: PgPool) {
    // AB6.
    let app = TestApp::new(pool.clone()).await;
    let budi = budi(&app).await;
    let id = invited(&app, &budi, SARI, &["teacher"]).await;
    let (_, sari) = account(&app, SARI).await;

    let responses = tokio::time::timeout(
        Duration::from_secs(20),
        join_all((0..10).map(|_| accept(&app, &sari, id))),
    )
    .await
    .unwrap();

    let ok = responses
        .iter()
        .filter(|r| r.status() == StatusCode::NO_CONTENT)
        .count();
    assert_eq!(ok, 1);
    assert!(
        responses
            .iter()
            .all(|r| [StatusCode::NO_CONTENT, StatusCode::CONFLICT].contains(&r.status()))
    );
    assert_eq!(member_count(&app).await, 2);
}

#[sqlx::test]
async fn an_accept_against_a_withdrawal_ends_in_one_state(pool: PgPool) {
    // AB6.
    let app = TestApp::new(pool.clone()).await;
    let budi = budi(&app).await;
    let id = invited(&app, &budi, SARI, &["teacher"]).await;
    let (_, sari) = account(&app, SARI).await;

    let (taken, gone) = tokio::time::timeout(Duration::from_secs(20), async {
        tokio::join!(
            accept(&app, &sari, id),
            withdraw(&app, &budi.token, budi.tenant, id)
        )
    })
    .await
    .unwrap();

    let status = status_of(&pool, id).await;
    let members = member_count(&app).await;
    if taken.status() == StatusCode::NO_CONTENT {
        assert_eq!((status.as_str(), members), ("accepted", 2));
        assert_eq!(gone.status(), StatusCode::CONFLICT);
    } else {
        assert_eq!((status.as_str(), members), ("withdrawn", 1));
        assert_eq!(gone.status(), StatusCode::NO_CONTENT);
        expect_code(taken, StatusCode::CONFLICT, "invitation_ended").await;
    }
}

#[sqlx::test]
async fn an_accept_and_a_sign_in_of_the_same_account_both_succeed(pool: PgPool) {
    // data.md → Data rules: the account holds a pointer to this Lembaga, so the sign-in takes its
    // key lock while the accept holds the lock of the Lembaga. The trigger holds the accept there.
    let app = TestApp::new(pool.clone()).await;
    let budi = budi(&app).await;
    let id = invited(&app, &budi, SARI, &["teacher"]).await;
    let (sari_id, sari) = account(&app, SARI).await;
    sqlx::query("UPDATE portal_accounts SET last_tenant_id = $2 WHERE id = $1")
        .bind(sari_id)
        .bind(budi.tenant)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::raw_sql(
        "CREATE FUNCTION hold_accept() RETURNS trigger LANGUAGE plpgsql AS $$
         BEGIN PERFORM pg_advisory_xact_lock(4712); RETURN NEW; END $$;
         CREATE TRIGGER hold_accept BEFORE UPDATE ON portal_invitations
             FOR EACH ROW EXECUTE FUNCTION hold_accept();",
    )
    .execute(&pool)
    .await
    .unwrap();
    let mut holder = pool.begin().await.unwrap();
    sqlx::query("SELECT pg_advisory_xact_lock(4712)")
        .execute(&mut *holder)
        .await
        .unwrap();
    let sign_in_while_held = async {
        wait_for_a_blocked_statement(&pool).await;
        let signed_in = tokio::time::timeout(Duration::from_secs(5), sign_in(&app, SARI)).await;
        holder.commit().await.unwrap();
        signed_in
    };

    let (taken, signed_in) = tokio::time::timeout(Duration::from_secs(20), async {
        tokio::join!(accept(&app, &sari, id), sign_in_while_held)
    })
    .await
    .unwrap();

    assert!(signed_in.is_ok(), "the sign-in waited for the accept");
    assert_eq!(taken.status(), StatusCode::NO_CONTENT);
    assert_eq!(member_count(&app).await, 2);
}

struct Seeded {
    owner: Owner,
    guest: String,
    decliner: String,
    target: Uuid,
    wanted: Uuid,
    declined: Uuid,
}

/// The rows of one statement count, with `n` more rows around them.
async fn seed_routes(app: &TestApp, n: usize) -> Seeded {
    let owner = lembaga(app, &format!("boss{n}@example.test"), "Hitungan").await;
    let guest = format!("guest{n}@example.test");
    for k in 0..n {
        // Other open invitations of this Lembaga and of other ones for the same person.
        invited(
            app,
            &owner,
            &format!("other{n}-{k}@example.test"),
            &["teacher"],
        )
        .await;
        let other = lembaga(app, &format!("o{n}-{k}@example.test"), "Lain").await;
        invited(app, &other, &guest, &["teacher"]).await;
        // Outside the 24 hours, so the daily limit of BR8 does not interfere.
        sqlx::query("UPDATE portal_invitation_sends SET sent_at = now() - interval '25 hours'")
            .execute(app.pool())
            .await
            .unwrap();
    }
    let target = invited(app, &owner, &format!("t{n}@example.test"), &["teacher"]).await;
    let wanted = invited(app, &owner, &guest, &["teacher"]).await;
    let declined = invited(app, &owner, &format!("d{n}@example.test"), &["teacher"]).await;
    let (_, guest) = account(app, &guest).await;
    let (_, decliner) = account(app, &format!("d{n}@example.test")).await;
    Seeded {
        owner,
        guest,
        decliner,
        target,
        wanted,
        declined,
    }
}

/// Statements of each invitation route with `n` more rows around it.
async fn route_statement_counts(app: &TestApp, pool: &PgPool, n: usize) -> [usize; 8] {
    let Seeded {
        owner,
        guest,
        decliner,
        target,
        wanted,
        declined,
    } = seed_routes(app, n).await;
    let listing = || {
        in_tenant(
            app,
            (Method::GET, INVITATIONS),
            &owner.token,
            owner.tenant,
            None,
        )
    };
    listing().await; // warm-up
    refresh_sessions(pool).await;
    let (response, list) = count_statements(app, listing()).await;
    assert_eq!(response.status(), StatusCode::OK);
    let (response, mine) = count_statements(app, own(app, &guest)).await;
    assert!(response["items"].is_array());
    let (response, detail) =
        count_statements(app, app.get(&format!("{OWN}/{wanted}"), Some(&guest))).await;
    assert_eq!(response.status(), StatusCode::OK);
    let (response, inviting) = count_statements(
        app,
        invite(app, &owner, &format!("new{n}@example.test"), &["teacher"]),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);
    sqlx::query("UPDATE portal_mail_requests SET last_sent_at = now() - interval '2 minutes'")
        .execute(pool)
        .await
        .unwrap();
    let (response, again) = count_statements(
        app,
        resend(app, &owner.token, owner.tenant, target, Uuid::now_v7()),
    )
    .await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    let (response, gone) =
        count_statements(app, withdraw(app, &owner.token, owner.tenant, target)).await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    let (response, taken) = count_statements(app, accept(app, &guest, wanted)).await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    let (response, refused) = count_statements(app, decline(app, &decliner, declined)).await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    [list, mine, detail, inviting, again, gone, taken, refused]
}

#[sqlx::test]
async fn each_invitation_route_runs_the_same_statements_for_1_and_20_rows(pool: PgPool) {
    // T09.
    let app = TestApp::with_one_connection(pool.clone()).await;

    let one = route_statement_counts(&app, &pool, 1).await;
    let twenty = route_statement_counts(&app, &pool, 20).await;

    assert_eq!(one, twenty);
}

#[sqlx::test]
async fn another_tenant_is_404_and_invisible(pool: PgPool) {
    // AB1, T10: a live invitation id of another Lembaga.
    let app = TestApp::new(pool.clone()).await;
    let budi = budi(&app).await;
    let other = lembaga(&app, "dewi@example.test", "Lain").await;
    let id = invited(&app, &other, SARI, &["teacher"]).await;

    let again = resend(&app, &budi.token, budi.tenant, id, Uuid::now_v7()).await;
    let gone = withdraw(&app, &budi.token, budi.tenant, id).await;

    expect_code(again, StatusCode::NOT_FOUND, "not_found").await;
    expect_code(gone, StatusCode::NOT_FOUND, "not_found").await;
    assert_eq!(status_of(&pool, id).await, "open");
    let list = in_tenant(
        &app,
        (Method::GET, INVITATIONS),
        &budi.token,
        budi.tenant,
        None,
    )
    .await;
    assert_eq!(body_json(list).await["items"], json!([]));
}

#[sqlx::test]
async fn parallel_requests_never_give_a_fourth_seat(pool: PgPool) {
    // T07, BR2, AB7: 10 creates, an accept, and a promotion of one account across two Lembaga.
    let app = TestApp::new(pool.clone()).await;
    let budi = budi(&app).await;
    let dewi = lembaga(&app, "dewi@example.test", "Lain").await;
    let invitation = invited(&app, &dewi, SARI, &["owner"]).await;
    let (sari_id, sari) = account(&app, SARI).await;
    create(&app, &sari, "Satu").await;
    let teacher = seed_member(&pool, budi.tenant, sari_id, &["teacher"]).await;
    let body = new_tenant("Balapan");
    let creates = join_all((0..10).map(|_| create_with_key(&app, &sari, Uuid::now_v7(), &body)));
    let promotion = json!({ "roles": ["owner"], "reason": "Tugas baru", "version": 1 });
    let uri = format!("/portal/tenant/members/{teacher}/roles");

    let (created, accepted, promoted) = tokio::time::timeout(Duration::from_secs(30), async {
        tokio::join!(
            creates,
            accept(&app, &sari, invitation),
            in_tenant(
                &app,
                (Method::PUT, &uri),
                &budi.token,
                budi.tenant,
                Some(&promotion)
            )
        )
    })
    .await
    .unwrap();

    let mut taken = 0;
    for response in created.into_iter().chain([accepted, promoted]) {
        if response.status().is_success() {
            taken += 1;
        } else {
            expect_code(response, StatusCode::CONFLICT, "owner_limit").await;
        }
    }
    assert_eq!(taken, 2);
    let slots: Vec<i16> = sqlx::query_scalar(
        "SELECT owner_slot FROM portal_members
          WHERE account_id = $1 AND owner_slot IS NOT NULL ORDER BY owner_slot",
    )
    .bind(sari_id)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(slots, [1, 2, 3]);
}
