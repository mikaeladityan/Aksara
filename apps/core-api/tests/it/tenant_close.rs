//! Close and reopen of a Lembaga (BR20, BR21; docs/modules/lembaga/).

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
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::common::{
    TestApp, body_json, count_statements,
    tenants::{
        account, call, create, expect_code, in_tenant, my_tenants, refresh_sessions, seed_member,
        sign_in, switch,
    },
};

const CLOSE: &str = "/portal/tenant/close";
const INVITATIONS: &str = "/portal/tenant/invitations";
const NAME: &str = "Bimbel Cerdas";
const REASON: &str = "Lembaga sudah tidak aktif.";

struct Person {
    account: Uuid,
    member: Uuid,
    token: String,
}

/// A Lembaga `NAME` with its creator as Pemilik.
async fn lembaga(app: &TestApp, pool: &PgPool, who: &str) -> (Uuid, Person) {
    let (account, token) = account(app, &format!("{who}@example.test")).await;
    let tenant = create(app, &token, NAME).await;
    let member = sqlx::query_scalar(
        "SELECT id FROM portal_members WHERE tenant_id = $1 AND account_id = $2",
    )
    .bind(tenant)
    .bind(account)
    .fetch_one(pool)
    .await
    .unwrap();
    let owner = Person {
        account,
        member,
        token,
    };
    (tenant, owner)
}

/// Another member with `roles`, with the Lembaga active.
async fn person(app: &TestApp, pool: &PgPool, tenant: Uuid, who: &str, roles: &[&str]) -> Person {
    let (account, token) = account(app, &format!("{who}@example.test")).await;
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

fn closing(name: &str, reason: &str) -> Value {
    json!({ "name": name, "reason": reason })
}

async fn close(app: &TestApp, token: &str, tenant: Uuid) -> Response {
    let body = closing(NAME, REASON);
    in_tenant(app, (Method::POST, CLOSE), token, tenant, Some(&body)).await
}

async fn reopen(app: &TestApp, token: &str, tenant: Uuid) -> Response {
    let uri = format!("/portal/me/tenants/{tenant}/reopen");
    call(app, (Method::POST, &uri), token, &[], None).await
}

async fn invite(app: &TestApp, token: &str, tenant: Uuid, email: &str) -> Response {
    let headers = [
        ("x-expected-tenant", tenant.to_string()),
        ("idempotency-key", Uuid::now_v7().to_string()),
    ];
    let body = json!({ "email": email, "roles": ["teacher"] });
    call(
        app,
        (Method::POST, INVITATIONS),
        token,
        &headers,
        Some(&body),
    )
    .await
}

async fn invited(app: &TestApp, token: &str, tenant: Uuid, email: &str) -> Uuid {
    let response = invite(app, token, tenant, email).await;
    assert_eq!(response.status(), StatusCode::CREATED, "invite {email}");
    Uuid::parse_str(body_json(response).await["id"].as_str().unwrap()).unwrap()
}

async fn profile(app: &TestApp, token: &str, tenant: Uuid) -> Response {
    in_tenant(app, (Method::GET, "/portal/tenant"), token, tenant, None).await
}

async fn close_jobs(pool: &PgPool) -> Vec<Value> {
    sqlx::query_scalar("SELECT payload FROM outbox_jobs WHERE queue = 'portal_tenants.closed_mail'")
        .fetch_all(pool)
        .await
        .unwrap()
}

async fn count_of(pool: &PgPool, sql: &'static str, tenant: Uuid) -> i64 {
    sqlx::query_scalar(sql)
        .bind(tenant)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn is_closed(pool: &PgPool, tenant: Uuid) -> bool {
    sqlx::query_scalar("SELECT closed_at IS NOT NULL FROM tenants WHERE id = $1")
        .bind(tenant)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn closed_since(pool: &PgPool, tenant: Uuid, age: &str) {
    sqlx::query("UPDATE tenants SET closed_at = now() - $2::interval WHERE id = $1")
        .bind(tenant)
        .bind(age)
        .execute(pool)
        .await
        .unwrap();
}

/// Waits until `n` statements of this database wait for a lock.
async fn wait_for_blocked(pool: &PgPool, n: i64) {
    let waiting = "SELECT count(*) FROM pg_stat_activity
                    WHERE wait_event_type = 'Lock' AND datname = current_database()";
    while sqlx::query_scalar::<_, i64>(waiting)
        .fetch_one(pool)
        .await
        .unwrap()
        < n
    {
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

/// Runs a close, then `second`, both behind a lock of the Lembaga that the test holds, so both
/// passed the gate while it was open. The close is first in the queue.
async fn close_first(
    app: &TestApp,
    pool: &PgPool,
    (tenant, token): (Uuid, &str),
    second: impl Future<Output = Response>,
) -> (Response, Response) {
    let mut holder = pool.begin().await.unwrap();
    sqlx::query("SELECT 1 FROM tenants WHERE id = $1 FOR NO KEY UPDATE")
        .bind(tenant)
        .execute(&mut *holder)
        .await
        .unwrap();
    let late = async {
        wait_for_blocked(pool, 1).await;
        second.await
    };
    let release = async {
        wait_for_blocked(pool, 2).await;
        holder.commit().await.unwrap();
    };
    let (first, late, ()) = tokio::time::timeout(Duration::from_secs(20), async {
        tokio::join!(close(app, token, tenant), late, release)
    })
    .await
    .unwrap();
    (first, late)
}

#[sqlx::test]
async fn a_close_mails_every_owner_and_keeps_the_data(pool: PgPool) {
    // AC14, AB11, BR20.
    let app = TestApp::new(pool.clone()).await;
    let (tenant, budi) = lembaga(&app, &pool, "budi").await;
    let dewi = person(&app, &pool, tenant, "dewi", &["owner"]).await;
    let sari = person(&app, &pool, tenant, "sari", &["teacher"]).await;
    let open = invited(&app, &budi.token, tenant, "new@example.test").await;

    let response = close(&app, &budi.token, tenant).await;

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    assert!(is_closed(&pool, tenant).await);
    let jobs = close_jobs(&pool).await;
    let mut mailed: Vec<&str> = jobs
        .iter()
        .map(|job| job["account_id"].as_str().unwrap())
        .collect();
    mailed.sort_unstable();
    let mut owners = [budi.account.to_string(), dewi.account.to_string()];
    owners.sort();
    assert_eq!(mailed, owners);
    for job in &jobs {
        assert_eq!(job["tenant_id"], json!(tenant));
        assert_eq!(job.as_object().map(serde_json::Map::len), Some(3), "{job}");
    }
    let status: String = sqlx::query_scalar("SELECT status FROM portal_invitations WHERE id = $1")
        .bind(open)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(status, "withdrawn");
    assert_eq!(
        count_of(
            &pool,
            "SELECT count(*) FROM portal_members WHERE tenant_id = $1",
            tenant
        )
        .await,
        3
    );
    assert_eq!(
        app.count(
            "SELECT count(*) FROM portal_sessions WHERE active_tenant_id IS NOT NULL
             UNION ALL SELECT count(*) FROM portal_accounts WHERE last_tenant_id IS NOT NULL
             ORDER BY 1 DESC LIMIT 1"
        )
        .await,
        0
    );
    let (reason, payload): (String, String) = sqlx::query_as(
        "SELECT payload->>'reason', payload::text FROM audit_logs
          WHERE action = 'portal_tenants.close' AND tenant_id = $1",
    )
    .bind(tenant)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(reason, REASON);
    assert!(!payload.contains(NAME) && !payload.contains("@example"));

    // Nobody can open it any more.
    for token in [&budi.token, &dewi.token, &sari.token] {
        let read = profile(&app, token, tenant).await;
        expect_code(read, StatusCode::CONFLICT, "no_active_tenant").await;
        let again = switch(&app, token, tenant).await;
        expect_code(again, StatusCode::NOT_FOUND, "not_a_member").await;
    }
    let owned = my_tenants(&app, &budi.token).await;
    assert_eq!(owned["items"][0]["status"], "closed");
    assert!(owned["items"][0]["delete_after"].is_string());
    assert_eq!(my_tenants(&app, &sari.token).await["items"], json!([]));
}

#[sqlx::test]
async fn a_sign_in_after_a_close_has_no_active_lembaga(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (tenant, budi) = lembaga(&app, &pool, "budi").await;
    assert_eq!(
        close(&app, &budi.token, tenant).await.status(),
        StatusCode::NO_CONTENT
    );

    let token = sign_in(&app, "budi@example.test").await;

    assert_eq!(my_tenants(&app, &token).await["active"], Value::Null);
}

#[sqlx::test]
async fn a_close_takes_the_typed_name_and_a_reason(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (tenant, budi) = lembaga(&app, &pool, "budi").await;
    let long = "a".repeat(501);

    for body in [closing("bimbel cerdas", REASON), closing("Lain", REASON)] {
        let response = in_tenant(
            &app,
            (Method::POST, CLOSE),
            &budi.token,
            tenant,
            Some(&body),
        )
        .await;
        expect_code(response, StatusCode::UNPROCESSABLE_ENTITY, "name_mismatch").await;
    }
    for body in [
        closing(NAME, "abcd"),
        closing(NAME, &long),
        json!({ "name": NAME }),
        json!({ "reason": REASON }),
    ] {
        let response = in_tenant(
            &app,
            (Method::POST, CLOSE),
            &budi.token,
            tenant,
            Some(&body),
        )
        .await;
        assert!(response.status().is_client_error(), "{body}");
    }

    assert!(!is_closed(&pool, tenant).await);
    assert_eq!(app.count("SELECT count(*) FROM outbox_jobs").await, 0);
}

#[sqlx::test]
async fn close_and_reopen_need_a_session(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let reopen_uri = format!("/portal/me/tenants/{}/reopen", Uuid::now_v7());

    for uri in [CLOSE, &reopen_uri] {
        let response = call(&app, (Method::POST, uri), "not-a-token", &[], None).await;
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED, "{uri}");
    }
}

#[sqlx::test]
async fn only_an_owner_closes(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (tenant, _) = lembaga(&app, &pool, "budi").await;
    let admin = person(&app, &pool, tenant, "dewi", &["admin"]).await;
    let teacher = person(&app, &pool, tenant, "sari", &["teacher"]).await;

    for token in [&admin.token, &teacher.token] {
        let response = close(&app, token, tenant).await;
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
    }

    assert!(!is_closed(&pool, tenant).await);
}

#[sqlx::test]
async fn an_owner_reopens_within_30_days(pool: PgPool) {
    // AC15, BR21.
    let app = TestApp::new(pool.clone()).await;
    let (tenant, budi) = lembaga(&app, &pool, "budi").await;
    let sari = person(&app, &pool, tenant, "sari", &["teacher"]).await;
    let old = invited(&app, &budi.token, tenant, "new@example.test").await;
    assert_eq!(
        close(&app, &budi.token, tenant).await.status(),
        StatusCode::NO_CONTENT
    );
    closed_since(&pool, tenant, "29 days").await;

    let response = reopen(&app, &budi.token, tenant).await;

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    assert!(!is_closed(&pool, tenant).await);
    // It does not become active by itself.
    assert_eq!(my_tenants(&app, &budi.token).await["active"], Value::Null);
    for token in [&budi.token, &sari.token] {
        assert_eq!(
            switch(&app, token, tenant).await.status(),
            StatusCode::NO_CONTENT
        );
        assert_eq!(profile(&app, token, tenant).await.status(), StatusCode::OK);
    }
    let status: String = sqlx::query_scalar("SELECT status FROM portal_invitations WHERE id = $1")
        .bind(old)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(status, "withdrawn");
    assert_eq!(
        app.count("SELECT count(*) FROM audit_logs WHERE action = 'portal_tenants.reopen'")
            .await,
        1
    );
    let again = reopen(&app, &budi.token, tenant).await;
    expect_code(again, StatusCode::CONFLICT, "invalid_state").await;
}

#[sqlx::test]
async fn a_reopen_after_30_days_is_refused(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (tenant, budi) = lembaga(&app, &pool, "budi").await;
    closed_since(&pool, tenant, "30 days 1 second").await;

    let response = reopen(&app, &budi.token, tenant).await;

    expect_code(response, StatusCode::CONFLICT, "invalid_state").await;
    assert!(is_closed(&pool, tenant).await);
}

#[sqlx::test]
async fn a_reopen_of_another_or_without_the_owner_role_is_404(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (tenant, budi) = lembaga(&app, &pool, "budi").await;
    let admin = person(&app, &pool, tenant, "dewi", &["admin"]).await;
    let (_, stranger) = account(&app, "other@example.test").await;
    closed_since(&pool, tenant, "1 day").await;

    for (token, id) in [
        (&admin.token, tenant),
        (&stranger, tenant),
        (&budi.token, Uuid::now_v7()),
    ] {
        let response = reopen(&app, token, id).await;
        expect_code(response, StatusCode::NOT_FOUND, "not_a_member").await;
    }

    assert!(is_closed(&pool, tenant).await);
}

#[sqlx::test]
async fn a_close_beats_every_waiting_write(pool: PgPool) {
    // AB15: each waiting write passed the gate, then finds the Lembaga closed.
    let app = TestApp::new(pool.clone()).await;

    let (tenant, budi) = lembaga(&app, &pool, "invite").await;
    let other = person(&app, &pool, tenant, "other1", &["owner"]).await;
    let write = invite(&app, &other.token, tenant, "late@example.test");
    let (closed, late) = close_first(&app, &pool, (tenant, &budi.token), write).await;
    assert_eq!(closed.status(), StatusCode::NO_CONTENT);
    expect_code(late, StatusCode::NOT_FOUND, "not_a_member").await;

    let (tenant, budi) = lembaga(&app, &pool, "roles").await;
    let other = person(&app, &pool, tenant, "other2", &["owner"]).await;
    let target = person(&app, &pool, tenant, "target", &["teacher"]).await;
    let uri = format!("/portal/tenant/members/{}/roles", target.member);
    let body = json!({ "roles": ["proctor"], "reason": REASON, "version": 1 });
    let write = in_tenant(&app, (Method::PUT, &uri), &other.token, tenant, Some(&body));
    let (closed, late) = close_first(&app, &pool, (tenant, &budi.token), write).await;
    assert_eq!(closed.status(), StatusCode::NO_CONTENT);
    expect_code(late, StatusCode::NOT_FOUND, "not_a_member").await;

    let (tenant, budi) = lembaga(&app, &pool, "accept").await;
    let id = invited(&app, &budi.token, tenant, "sari@example.test").await;
    let (_, sari) = account(&app, "sari@example.test").await;
    let uri = format!("/portal/me/invitations/{id}/accept");
    let empty = json!({});
    let write = app.post_json(&uri, Some(&sari), &empty);
    let (closed, late) = close_first(&app, &pool, (tenant, &budi.token), write).await;
    assert_eq!(closed.status(), StatusCode::NO_CONTENT);
    expect_code(late, StatusCode::NOT_FOUND, "not_found").await;

    assert_eq!(
        app.count("SELECT count(*) FROM portal_invitations WHERE email = 'late@example.test'")
            .await,
        0
    );
    assert_eq!(
        app.count("SELECT count(*) FROM portal_members WHERE 'proctor' = ANY (roles)")
            .await,
        0
    );
    assert_eq!(
        count_of(
            &pool,
            "SELECT count(*) FROM portal_members WHERE tenant_id = $1",
            tenant
        )
        .await,
        1
    );
}

#[sqlx::test]
async fn a_repeated_close_sends_one_mail_per_owner(pool: PgPool) {
    // AB17: in sequence the session points nowhere any more; in parallel the lock decides.
    let app = TestApp::new(pool.clone()).await;
    let (tenant, budi) = lembaga(&app, &pool, "budi").await;
    person(&app, &pool, tenant, "dewi", &["owner"]).await;

    let first = close(&app, &budi.token, tenant).await;
    let second = close(&app, &budi.token, tenant).await;

    assert_eq!(first.status(), StatusCode::NO_CONTENT);
    expect_code(second, StatusCode::CONFLICT, "no_active_tenant").await;
    assert_eq!(close_jobs(&pool).await.len(), 2);

    let (tenant, budi) = lembaga(&app, &pool, "other").await;
    let dewi = person(&app, &pool, tenant, "third", &["owner"]).await;
    let repeat = close(&app, &dewi.token, tenant);
    let (first, second) = close_first(&app, &pool, (tenant, &budi.token), repeat).await;

    assert_eq!(first.status(), StatusCode::NO_CONTENT);
    expect_code(second, StatusCode::NOT_FOUND, "not_a_member").await;
    assert_eq!(close_jobs(&pool).await.len(), 4);
    assert_eq!(
        app.count("SELECT count(*) FROM audit_logs WHERE action = 'portal_tenants.close'")
            .await,
        2
    );
}

/// The statements of a close and of a reopen, with `others` more Pemilik and open invitations.
async fn statement_counts(app: &TestApp, pool: &PgPool, others: usize) -> [usize; 2] {
    let (tenant, budi) = lembaga(app, pool, &format!("boss{others}")).await;
    for n in 0..others {
        person(app, pool, tenant, &format!("owner{others}-{n}"), &["owner"]).await;
        sqlx::query(
            "INSERT INTO portal_invitations (tenant_id, id, email, roles, invited_by, expires_at)
             VALUES ($1, uuidv7(), $2, ARRAY['teacher'], $3, now() + interval '7 days')",
        )
        .bind(tenant)
        .bind(format!("open{others}-{n}@example.test"))
        .bind(budi.account)
        .execute(pool)
        .await
        .unwrap();
    }
    refresh_sessions(pool).await;
    let (closed, closing) = count_statements(app, close(app, &budi.token, tenant)).await;
    assert_eq!(closed.status(), StatusCode::NO_CONTENT);
    let (opened, opening) = count_statements(app, reopen(app, &budi.token, tenant)).await;
    assert_eq!(opened.status(), StatusCode::NO_CONTENT);
    [closing, opening]
}

#[sqlx::test]
async fn close_and_reopen_run_the_same_statements_for_1_and_20_rows(pool: PgPool) {
    // T09.
    let app = TestApp::with_one_connection(pool.clone()).await;

    let one = statement_counts(&app, &pool, 1).await;
    let twenty = statement_counts(&app, &pool, 20).await;

    assert_eq!(one, twenty);
}

#[sqlx::test]
async fn a_close_reason_with_a_control_character_is_refused(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (_, budi) = account(&app, "budi@example.test").await;
    let tenant = create(&app, &budi, NAME).await;

    for reason in ["alasan\0x", "alasan\u{7}x"] {
        let body = closing(NAME, reason);
        let response = in_tenant(&app, (Method::POST, CLOSE), &budi, tenant, Some(&body)).await;
        assert_eq!(
            response.status(),
            StatusCode::UNPROCESSABLE_ENTITY,
            "{reason:?}"
        );
    }
    assert!(!is_closed(&pool, tenant).await);
}

#[sqlx::test]
async fn a_close_reason_with_an_email_is_refused(pool: PgPool) {
    // BR23, S28.
    let app = TestApp::new(pool.clone()).await;
    let (_, budi) = account(&app, "budi@example.test").await;
    let tenant = create(&app, &budi, NAME).await;
    let body = closing(NAME, "diminta siti@example.test");

    let response = in_tenant(&app, (Method::POST, CLOSE), &budi, tenant, Some(&body)).await;

    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body_json(response).await["details"][0]["path"], "reason");
    assert!(!is_closed(&pool, tenant).await);
}

#[sqlx::test]
async fn a_close_reason_may_hold_line_breaks_and_a_tab(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let (_, budi) = account(&app, "budi@example.test").await;
    let tenant = create(&app, &budi, NAME).await;
    let body = closing(NAME, "Baris satu\r\nBaris dua\n\tbaris tiga");

    let response = in_tenant(&app, (Method::POST, CLOSE), &budi, tenant, Some(&body)).await;

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    assert!(is_closed(&pool, tenant).await);
}
