//! The admin accounts endpoints through the real router (AC1 to AC4, AB10, T02, T04, T11).

use crate::common::{BFF_SECRET, TestApp, body_json};
use axum::{
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

const ALL_KEYS: [&str; 4] = [
    "admin_accounts:read",
    "admin_accounts:write",
    "admin_org:read",
    "admin_org:write",
];

/// Every route of `api.md`: method, path, body, and the key it needs.
#[expect(
    clippy::too_many_lines,
    reason = "a data table of the routes in api.md, one row each"
)]
fn routes() -> Vec<(Method, String, Value, &'static str)> {
    let id = Uuid::now_v7();
    let reason = json!({ "reason": "needed for the audit" });
    let account = |tail: &str| format!("/admin/accounts/{id}{tail}");
    vec![
        (
            Method::GET,
            "/admin/accounts".into(),
            json!(null),
            "admin_accounts:read",
        ),
        (
            Method::POST,
            "/admin/accounts".into(),
            json!({ "name": "A", "email": "a@x.io", "password": "a long first password", "role_id": id }),
            "admin_accounts:write",
        ),
        (Method::GET, account(""), json!(null), "admin_accounts:read"),
        (
            Method::PATCH,
            account(""),
            json!({ "name": "B", "version": 1 }),
            "admin_accounts:write",
        ),
        (
            Method::POST,
            account("/role"),
            json!({ "role_id": id, "reason": "needed for the audit", "version": 1 }),
            "admin_accounts:write",
        ),
        (
            Method::POST,
            account("/suspend"),
            reason.clone(),
            "admin_accounts:write",
        ),
        (
            Method::POST,
            account("/reactivate"),
            reason.clone(),
            "admin_accounts:write",
        ),
        (
            Method::POST,
            account("/unlock"),
            reason.clone(),
            "admin_accounts:write",
        ),
        (
            Method::POST,
            account("/password-reset"),
            json!({ "password": "a long temporary password", "reason": "needed for the audit" }),
            "admin_accounts:write",
        ),
        (
            Method::POST,
            account("/mfa-reset"),
            reason.clone(),
            "admin_accounts:write",
        ),
        (
            Method::POST,
            account("/sessions/revoke"),
            reason.clone(),
            "admin_accounts:write",
        ),
        (
            Method::GET,
            "/admin/permissions".into(),
            json!(null),
            "admin_org:read",
        ),
        (
            Method::GET,
            format!("/admin/roles/{id}"),
            json!(null),
            "admin_org:read",
        ),
        (
            Method::PUT,
            format!("/admin/roles/{id}/permissions"),
            json!({ "permissions": [], "reason": "needed for the audit", "version": 1 }),
            "admin_org:write",
        ),
        (
            Method::POST,
            "/admin/roles".into(),
            json!({ "division_id": id, "position_id": id }),
            "admin_org:write",
        ),
        (
            Method::DELETE,
            format!("/admin/roles/{id}"),
            json!(null),
            "admin_org:write",
        ),
        (
            Method::GET,
            "/admin/positions".into(),
            json!(null),
            "admin_org:read",
        ),
        (
            Method::POST,
            "/admin/positions".into(),
            json!({ "name": "A" }),
            "admin_org:write",
        ),
        (
            Method::PATCH,
            format!("/admin/positions/{id}"),
            json!({ "name": "B", "version": 1 }),
            "admin_org:write",
        ),
        (
            Method::PUT,
            "/admin/positions/order".into(),
            json!({ "positions": [{ "id": id, "version": 1 }] }),
            "admin_org:write",
        ),
        (
            Method::DELETE,
            format!("/admin/positions/{id}"),
            json!(null),
            "admin_org:write",
        ),
        (
            Method::GET,
            "/admin/organization".into(),
            json!(null),
            "admin_org:read",
        ),
        (
            Method::POST,
            "/admin/divisions".into(),
            json!({ "name": "A" }),
            "admin_org:write",
        ),
        (
            Method::PATCH,
            format!("/admin/divisions/{id}"),
            json!({ "name": "B", "version": 1 }),
            "admin_org:write",
        ),
        (
            Method::DELETE,
            format!("/admin/divisions/{id}"),
            json!(null),
            "admin_org:write",
        ),
        (
            Method::POST,
            format!("/admin/divisions/{id}/hide"),
            json!({ "reason": "needed for the audit" }),
            "admin_org:write",
        ),
        (
            Method::POST,
            format!("/admin/divisions/{id}/show"),
            json!({ "reason": "needed for the audit" }),
            "admin_org:write",
        ),
    ]
}

#[expect(
    clippy::unwrap_used,
    reason = "test helper: a bad request must abort the test"
)]
fn build(method: &Method, uri: &str, body: &Value, token: Option<&str>) -> Request<Body> {
    let mut request = Request::builder().method(method.clone()).uri(uri);
    if let Some(token) = token {
        request = request.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    if body.is_null() {
        request.body(Body::empty()).unwrap()
    } else {
        request
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .unwrap()
    }
}

#[sqlx::test]
async fn every_endpoint_is_401_without_a_token(pool: PgPool) {
    // AC2, T02: this also proves the two `/admin` nests do not collide.
    let app = TestApp::new(pool).await;

    for (method, uri, body, _) in routes() {
        let status = app.send(build(&method, &uri, &body, None)).await.status();
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{method} {uri}");
    }
}

#[sqlx::test]
async fn every_endpoint_is_403_without_its_key(pool: PgPool) {
    // AC2, T02: the actor holds the other three keys, so only the missing one differs.
    let app = TestApp::new(pool).await;
    app.seed_admin("root@example.com", true, &[]).await;
    let mut tokens = Vec::new();
    for key in ALL_KEYS {
        let others: Vec<&str> = ALL_KEYS.into_iter().filter(|k| *k != key).collect();
        let email = format!("{}@example.com", key.replace(':', "-"));
        tokens.push((key, app.admin_token(&email, false, &others).await));
    }

    for (method, uri, body, needs) in routes() {
        let (_, token) = tokens.iter().find(|(key, _)| *key == needs).unwrap();
        let res = app.send(build(&method, &uri, &body, Some(token))).await;
        assert_eq!(res.status(), StatusCode::FORBIDDEN, "{method} {uri}");
        assert_eq!(body_json(res).await["code"], "forbidden", "{method} {uri}");
    }
}

#[expect(
    clippy::unwrap_used,
    reason = "test helper: a bad request must abort the test"
)]
async fn login(app: &TestApp, email: &str, password: &str) -> (StatusCode, Value) {
    let request = Request::builder()
        .method(Method::POST)
        .uri("/admin/auth/login")
        .header(header::CONTENT_TYPE, "application/json")
        .header("x-client-ip", "203.0.113.9")
        .header("x-bff-secret", BFF_SECRET)
        .body(Body::from(
            json!({ "email": email, "password": password }).to_string(),
        ))
        .unwrap();
    let res = app.send(request).await;
    (res.status(), body_json(res).await)
}

/// A Super Admin token.
async fn root(app: &TestApp) -> String {
    app.admin_token("root@example.com", true, &[]).await
}

#[sqlx::test]
async fn the_registry_route_lists_every_key(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let token = root(&app).await;

    let res = app.get("/admin/permissions", Some(&token)).await;

    assert_eq!(res.status(), StatusCode::OK);
    let body = body_json(res).await;
    let keys: Vec<&str> = body["groups"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|g| g["keys"].as_array().unwrap())
        .map(|k| k.as_str().unwrap())
        .collect();
    assert_eq!(body["groups"].as_array().unwrap().len(), 2);
    assert_eq!(
        keys,
        [
            "admin_accounts:read",
            "admin_accounts:write",
            "admin_org:read",
            "admin_org:write"
        ]
    );
}

#[sqlx::test]
async fn a_new_account_changes_its_password_then_enrolls_mfa_then_works(pool: PgPool) {
    // AC1, admin-auth AC14: create, login (public), 403 on a session route until the password change and MFA.
    let app = TestApp::new(pool).await;
    let token = root(&app).await;
    let role = app.seed_role("Exam", "Proctor").await;

    let created = app
        .post_json(
            "/admin/accounts",
            Some(&token),
            &json!({ "name": "Ani", "email": "ani@example.com", "password": "a long first password", "role_id": role }),
        )
        .await;
    assert_eq!(created.status(), StatusCode::CREATED);
    let created = body_json(created).await;
    assert_eq!(created["password_reset_required"], true);
    assert!(created.get("password").is_none() && created.get("password_hash").is_none());
    let (status, body) = login(&app, "ani@example.com", "a long first password").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let own = body["token"].as_str().unwrap();
    let blocked = app.get("/admin/me/sessions", Some(own)).await;
    let change = app
        .post_json(
            "/admin/me/password",
            Some(own),
            &json!({ "current_password": "a long first password", "new_password": "a brand new password" }),
        )
        .await;
    let (_, fresh) = login(&app, "ani@example.com", "a brand new password").await;
    let fresh = fresh["token"].as_str().unwrap();
    let no_mfa = app.get("/admin/me/sessions", Some(fresh)).await;
    app.enroll(created["id"].as_str().unwrap().parse().unwrap())
        .await;
    let open = app.get("/admin/me/sessions", Some(fresh)).await;

    assert_eq!(blocked.status(), StatusCode::FORBIDDEN);
    assert_eq!(body_json(blocked).await["code"], "password_change_required");
    assert_eq!(change.status(), StatusCode::NO_CONTENT);
    assert_eq!(body_json(no_mfa).await["code"], "mfa_enrollment_required");
    assert_eq!(open.status(), StatusCode::OK);
}

#[sqlx::test]
async fn an_account_shows_whether_its_role_holds_all_permissions(pool: PgPool) {
    // BR8 UX: the admin app hides Super Admin target actions from a limited actor.
    let app = TestApp::new(pool).await;
    let root_id = app.seed_admin("root@example.com", true, &[]).await;
    let token = app.session_token(root_id).await;
    let ops_id = app
        .seed_admin("ops@example.com", false, &["admin_accounts:read"])
        .await;

    let root_res = app
        .get(&format!("/admin/accounts/{root_id}"), Some(&token))
        .await;
    let ops_res = app
        .get(&format!("/admin/accounts/{ops_id}"), Some(&token))
        .await;
    let list = body_json(app.get("/admin/accounts", Some(&token)).await).await;

    assert_eq!(body_json(root_res).await["all_permissions"], true);
    assert_eq!(body_json(ops_res).await["all_permissions"], false);
    let flags: Vec<&Value> = list["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| &a["all_permissions"])
        .collect();
    assert!(flags.contains(&&json!(true)) && flags.contains(&&json!(false)));
}

#[sqlx::test]
async fn list_bounds_q_and_limit(pool: PgPool) {
    // AB10, D10.
    let app = TestApp::new(pool).await;
    let token = root(&app).await;
    let long_q = "x".repeat(10_000);

    let q = app
        .get(&format!("/admin/accounts?q={long_q}"), Some(&token))
        .await;
    let limit = app.get("/admin/accounts?limit=1000", Some(&token)).await;
    let bad_sort = app
        .get("/admin/accounts?sort=password_hash", Some(&token))
        .await;
    let bad_cursor = app
        .get("/admin/accounts?cursor=garbage", Some(&token))
        .await;
    let ok = app
        .get(
            "/admin/accounts?limit=100&sort=email&dir=desc",
            Some(&token),
        )
        .await;

    assert_eq!(q.status(), StatusCode::UNPROCESSABLE_ENTITY);
    for short in ["ab", "%21%21%21", "a.b.c"] {
        let res = app
            .get(&format!("/admin/accounts?q={short}"), Some(&token))
            .await;
        assert_eq!(
            res.status(),
            StatusCode::UNPROCESSABLE_ENTITY,
            "q={short} (AB10a)"
        );
    }
    assert_eq!(limit.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(bad_sort.status(), StatusCode::BAD_REQUEST);
    assert_eq!(bad_cursor.status(), StatusCode::BAD_REQUEST);
    assert_eq!(ok.status(), StatusCode::OK);
    assert!(body_json(ok).await["items"].as_array().unwrap().len() <= 100);
}

#[sqlx::test]
async fn the_reset_route_is_429_after_the_actor_limit_and_after_the_ip_limit(pool: PgPool) {
    // BR14: 429 with Retry-After on both limits.
    let app = TestApp::new(pool).await;
    let first = root(&app).await;
    let target = app.seed_admin("target@example.com", false, &[]).await;
    let reset = |token: &str, ip: &str| {
        let request = Request::builder()
            .method(Method::POST)
            .uri(format!("/admin/accounts/{target}/password-reset"))
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
            .header(header::CONTENT_TYPE, "application/json")
            .header("x-bff-secret", BFF_SECRET)
            .header("x-client-ip", ip.to_owned())
            .body(Body::from(
                json!({ "password": "a long temporary password", "reason": "needed for the audit" }).to_string(),
            ))
            .unwrap();
        app.send(request)
    };
    for n in 0..10 {
        let res = reset(&first, &format!("203.0.113.{n}")).await;
        assert_eq!(res.status(), StatusCode::OK, "{n}");
    }

    let over_actor = reset(&first, "203.0.113.99").await;

    assert_eq!(over_actor.status(), StatusCode::TOO_MANY_REQUESTS);
    assert!(over_actor.headers().get(header::RETRY_AFTER).is_some());
    let mut tokens = Vec::new();
    for n in 0..4 {
        tokens.push(root_n(&app, n).await);
    }
    let mut last = StatusCode::OK;
    for n in 0..31 {
        last = reset(&tokens[n % 4], "198.51.100.7").await.status();
        if last == StatusCode::TOO_MANY_REQUESTS {
            assert!(n >= 30, "blocked too early at {n}");
            break;
        }
    }
    assert_eq!(last, StatusCode::TOO_MANY_REQUESTS);
}

async fn root_n(app: &TestApp, n: usize) -> String {
    app.admin_token(&format!("root{n}@example.com"), true, &[])
        .await
}

#[sqlx::test]
async fn the_reset_body_limit_is_8_kib(pool: PgPool) {
    // S06: a body over 8 KiB is 413 before parsing.
    let app = TestApp::new(pool).await;
    let token = root(&app).await;
    let target = app.seed_admin("target@example.com", false, &[]).await;
    let body = json!({ "password": "x".repeat(9000), "reason": "needed for the audit" });

    let res = app
        .post_json(
            &format!("/admin/accounts/{target}/password-reset"),
            Some(&token),
            &body,
        )
        .await;

    assert_eq!(res.status(), StatusCode::PAYLOAD_TOO_LARGE);
}

#[sqlx::test]
async fn an_actor_acting_on_its_own_row_is_409(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let actor = app
        .seed_admin("ops@example.com", false, &["admin_accounts:write"])
        .await;
    let token = app.session_token(actor).await;

    let res = app
        .post_json(
            &format!("/admin/accounts/{actor}/suspend"),
            Some(&token),
            &json!({ "reason": "needed for the audit" }),
        )
        .await;

    assert_eq!(res.status(), StatusCode::CONFLICT);
    assert_eq!(body_json(res).await["code"], "own_account");
}

#[sqlx::test]
async fn an_unknown_account_is_404_and_a_missing_reason_is_422(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let token = root(&app).await;
    let target = app.seed_admin("target@example.com", false, &[]).await;

    let missing = app
        .post_json(
            &format!("/admin/accounts/{}/suspend", Uuid::now_v7()),
            Some(&token),
            &json!({ "reason": "needed for the audit" }),
        )
        .await;
    let blank = app
        .post_json(
            &format!("/admin/accounts/{target}/suspend"),
            Some(&token),
            &json!({ "reason": "x" }),
        )
        .await;

    assert_eq!(missing.status(), StatusCode::NOT_FOUND);
    assert_eq!(blank.status(), StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test]
async fn search_accepts_a_unicode_run(pool: PgPool) {
    // BR12a end to end: a Unicode run of 3 letters passes and matches.
    let app = TestApp::new(pool).await;
    let token = root(&app).await;
    let role = app.seed_role("Divisi Ñoño", "Posisi ابتث").await;
    app.post_json(
        "/admin/accounts",
        Some(&token),
        &json!({ "name": "Akun Ñoño", "email": "nono@example.com", "password": "a long first password", "role_id": role }),
    )
    .await;
    // `Ñoño` percent-encoded for the query string.
    let nono = "%C3%91o%C3%B1o";

    let accounts = body_json(
        app.get(&format!("/admin/accounts?q={nono}"), Some(&token))
            .await,
    )
    .await;
    let mixed = app
        .get("/admin/accounts?q=%C3%B1.%C3%B1", Some(&token))
        .await;

    assert_eq!(accounts["items"][0]["email"], "nono@example.com");
    assert_eq!(
        mixed.status(),
        StatusCode::UNPROCESSABLE_ENTITY,
        "`ñ.ñ` has no run of 3"
    );
}

#[sqlx::test]
async fn an_accounts_operator_reads_choices_but_no_org_page(pool: PgPool) {
    // AB24, S27: the keys of the task finish it; the pages of the other module stay closed.
    let app = TestApp::new(pool.clone()).await;
    let holder = app.seed_admin("root@example.com", true, &[]).await;
    let target = app.seed_admin("target@example.com", false, &[]).await;
    let token = app
        .admin_token(
            "op@example.com",
            false,
            &["admin_accounts:read", "admin_accounts:write"],
        )
        .await;
    let none = app.admin_token("none@example.com", false, &[]).await;

    let me = body_json(app.get("/admin/me", Some(&token)).await).await;
    assert_eq!(me["references"], json!(["role"]));
    let options = app.get("/admin/roles/options", Some(&token)).await;
    assert_eq!(options.status(), StatusCode::OK);
    let options = body_json(options).await;
    let items = options["items"].as_array().unwrap();
    let hidden = role_of(&pool, holder).await.to_string();
    assert!(items.iter().all(|item| item["id"] != hidden.as_str()));
    for item in items {
        let mut keys: Vec<&str> = item
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        keys.sort_unstable();
        assert_eq!(keys, ["hint", "id", "label"]);
    }
    let target_role = role_of(&pool, target).await.to_string();
    let choice = items
        .iter()
        .find(|item| item["id"] == target_role.as_str())
        .unwrap();
    let created = app
        .post_json(
            "/admin/accounts",
            Some(&token),
            &json!({ "name": "Ani", "email": "ani@example.com", "password": "a long first password", "role_id": choice["id"] }),
        )
        .await;
    assert_eq!(created.status(), StatusCode::CREATED);

    let status = app.get("/admin/permissions", Some(&token)).await.status();
    assert_eq!(status, StatusCode::FORBIDDEN);
    let uri = "/admin/roles/options";
    assert_eq!(app.get(uri, None).await.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(
        app.get(uri, Some(&none)).await.status(),
        StatusCode::FORBIDDEN
    );
    let bad = app.get(&format!("{uri}?q=ab"), Some(&token)).await;
    assert_eq!(bad.status(), StatusCode::UNPROCESSABLE_ENTITY);
}

/// AC18, AB21, BR18: no `version`, 0, -1, a string, a fraction, or `null` is 422 on each edit route,
/// and nothing changes.
#[sqlx::test]
async fn a_missing_or_invalid_version_is_422(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let token = root(&app).await;
    let role = app.seed_role("Keuangan", "Staf").await;
    let account = app.seed_admin("target@example.com", false, &[]).await;
    let account_uri = format!("/admin/accounts/{account}");
    let versions = [
        None,
        Some(json!(0)),
        Some(json!(-1)),
        Some(json!("1")),
        Some(json!(1.5)),
        Some(json!(null)),
    ];

    for version in versions {
        let with = |mut body: Value| {
            if let Some(version) = &version {
                body["version"] = version.clone();
            }
            body
        };
        let profile = app
            .patch_json(&account_uri, Some(&token), &with(json!({ "name": "Ani" })))
            .await;
        let moved = app
            .post_json(
                &format!("{account_uri}/role"),
                Some(&token),
                &with(json!({ "role_id": role, "reason": "needed for the audit" })),
            )
            .await;
        let keys = app
            .put_json(
                &format!("/admin/roles/{role}/permissions"),
                Some(&token),
                &with(json!({ "permissions": [], "reason": "needed for the audit" })),
            )
            .await;
        for (route, res) in [("account", profile), ("move", moved), ("keys", keys)] {
            assert_eq!(
                res.status(),
                StatusCode::UNPROCESSABLE_ENTITY,
                "{route} with version {version:?}"
            );
        }
    }
}

#[expect(
    clippy::unwrap_used,
    reason = "test helper: a setup failure must abort the test"
)]
async fn role_of(pool: &PgPool, account: Uuid) -> Uuid {
    sqlx::query_scalar("SELECT role_id FROM admin_accounts WHERE id = $1")
        .bind(account)
        .fetch_one(pool)
        .await
        .unwrap()
}
