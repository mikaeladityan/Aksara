//! The Position endpoints of docs/modules/admin-organization/api.md through the real router (OR1,
//! OR2, OR4, OR7, OR8, OR9, OR10, AB2, AB3, AB6, T07).

#![expect(
    clippy::unwrap_used,
    reason = "test helpers: a failed seed or read must abort the test"
)]

use axum::{http::StatusCode, response::Response};
use futures::future::join_all;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::common::{TestApp, body_json};

const URI: &str = "/admin/positions";
const ORDER_URI: &str = "/admin/positions/order";

fn uri(id: Uuid) -> String {
    format!("{URI}/{id}")
}

/// A Super Admin token. Its Position "Super Admin" is the only system one.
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

/// Normal Positions as (name, rank, version), by rank.
async fn ranks(pool: &PgPool) -> Vec<(String, i32, i32)> {
    sqlx::query_as(
        "SELECT name, rank, version FROM admin_positions WHERE NOT is_system ORDER BY rank",
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

fn ranked(list: &[(&str, i32, i32)]) -> Vec<(String, i32, i32)> {
    list.iter()
        .map(|(name, rank, version)| ((*name).to_owned(), *rank, *version))
        .collect()
}

async fn create(app: &TestApp, token: &str, name: &str) -> Uuid {
    let res = app
        .post_json(URI, Some(token), &json!({ "name": name }))
        .await;
    assert_eq!(res.status(), StatusCode::CREATED, "{name}");
    body_json(res).await["id"]
        .as_str()
        .unwrap()
        .parse()
        .unwrap()
}

/// The order body of `ids`, each with the `version` that is stored now; 1 for an unknown id.
async fn order_of(pool: &PgPool, ids: &[Uuid]) -> Value {
    let mut positions = Vec::new();
    for id in ids {
        let version: Option<i32> =
            sqlx::query_scalar("SELECT version FROM admin_positions WHERE id = $1")
                .bind(id)
                .fetch_optional(pool)
                .await
                .unwrap();
        positions.push(json!({ "id": id, "version": version.unwrap_or(1) }));
    }
    json!({ "positions": positions })
}

/// Positions "A", "B", "C", "D" at ranks 1 to 4.
async fn four(app: &TestApp, token: &str) -> Vec<Uuid> {
    let mut ids = Vec::new();
    for name in ["A", "B", "C", "D"] {
        ids.push(create(app, token, name).await);
    }
    ids
}

#[sqlx::test]
async fn positions_list_by_rank_with_the_system_one_last_and_their_role_counts(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let token = root(&app).await;
    app.seed_role("Exam", "Proctor").await;
    app.seed_role("Arsip", "Proctor").await;
    create(&app, &token, "Kasir").await;

    let res = app.get(URI, Some(&token)).await;

    assert_eq!(res.status(), StatusCode::OK);
    let body = body_json(res).await;
    let rows: Vec<(String, Value, i64)> = body["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            (
                p["name"].as_str().unwrap().to_owned(),
                p["rank"].clone(),
                p["role_count"].as_i64().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        rows,
        [
            ("Proctor".to_owned(), json!(1), 2),
            ("Kasir".to_owned(), json!(2), 0),
            ("Super Admin".to_owned(), Value::Null, 1),
        ]
    );
    assert_eq!(body["items"][2]["is_system"], true);
    assert_eq!(body["items"][0]["is_cross_division"], false);
    assert_eq!(body["items"][0]["version"], 1);
}

#[sqlx::test]
async fn a_new_position_gets_the_last_rank_and_an_audit_row(pool: PgPool) {
    // OR7, OR2, OR10.
    let app = TestApp::new(pool.clone()).await;
    let token = root(&app).await;
    create(&app, &token, "Staff").await;

    let res = app
        .post_json(
            URI,
            Some(&token),
            &json!({ "name": "  Manager  ", "is_cross_division": true }),
        )
        .await;

    assert_eq!(res.status(), StatusCode::CREATED);
    let body = body_json(res).await;
    assert_eq!(body["name"], "Manager");
    assert_eq!(body["rank"], 2);
    assert_eq!(body["is_cross_division"], true);
    assert_eq!(body["version"], 1);
    assert_eq!(body["role_count"], 0);
    let audit = audit_rows(&app, "admin_accounts.position_create").await;
    assert_eq!(audit.len(), 2);
    assert_eq!(
        audit[1]["after"],
        json!({ "name": "Manager", "rank": 2, "is_cross_division": true })
    );
}

#[sqlx::test]
async fn a_position_name_is_unique_everywhere_and_has_1_to_100_characters(pool: PgPool) {
    // OR2.
    let app = TestApp::new(pool.clone()).await;
    let token = root(&app).await;
    create(&app, &token, "Staff").await;

    let taken = app
        .post_json(URI, Some(&token), &json!({ "name": "sTAFF" }))
        .await;
    let system = app
        .post_json(URI, Some(&token), &json!({ "name": "super admin" }))
        .await;

    for res in [taken, system] {
        assert_eq!(
            code_of(res).await,
            (StatusCode::CONFLICT, "name_taken".into())
        );
    }
    for name in [String::new(), "   ".into(), "x".repeat(101)] {
        let res = app
            .post_json(URI, Some(&token), &json!({ "name": name }))
            .await;
        assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY, "{name:?}");
    }
    let padded = format!("  {}  ", "y".repeat(100));
    let ok = app
        .post_json(URI, Some(&token), &json!({ "name": padded }))
        .await;
    assert_eq!(ok.status(), StatusCode::CREATED);
    assert_eq!(ranks(&pool).await.len(), 2);
}

#[sqlx::test]
async fn the_101st_position_is_limit_reached(pool: PgPool) {
    // OR1.
    let app = TestApp::new(pool.clone()).await;
    let token = root(&app).await;
    sqlx::query(
        "INSERT INTO admin_positions (id, name, rank)
         SELECT gen_random_uuid(), 'P' || g, g FROM generate_series(1, 99) g",
    )
    .execute(&pool)
    .await
    .unwrap();

    let res = app
        .post_json(URI, Some(&token), &json!({ "name": "One more" }))
        .await;

    assert_eq!(
        code_of(res).await,
        (StatusCode::CONFLICT, "limit_reached".into())
    );
    assert_eq!(ranks(&pool).await.len(), 99);
}

#[sqlx::test]
async fn a_position_edit_adds_one_to_the_version_and_keeps_before_and_after(pool: PgPool) {
    // OR9, OR10.
    let app = TestApp::new(pool.clone()).await;
    let token = root(&app).await;
    let id = create(&app, &token, "Staf").await;

    let res = app
        .patch_json(
            &uri(id),
            Some(&token),
            &json!({ "name": "Staff", "is_cross_division": true, "version": 1 }),
        )
        .await;

    assert_eq!(res.status(), StatusCode::OK);
    let body = body_json(res).await;
    assert_eq!(
        (&body["name"], &body["version"]),
        (&json!("Staff"), &json!(2))
    );
    assert_eq!(body["is_cross_division"], true);
    let audit = audit_rows(&app, "admin_accounts.position_update").await;
    assert_eq!(audit.len(), 1);
    assert_eq!(
        audit[0]["before"],
        json!({ "name": "Staf", "is_cross_division": false })
    );
    assert_eq!(
        audit[0]["after"],
        json!({ "name": "Staff", "is_cross_division": true })
    );
}

#[sqlx::test]
async fn an_edit_that_changes_nothing_writes_nothing(pool: PgPool) {
    // OR9.
    let app = TestApp::new(pool.clone()).await;
    let token = root(&app).await;
    let id = create(&app, &token, "Staff").await;

    let same = app
        .patch_json(
            &uri(id),
            Some(&token),
            &json!({ "name": " Staff ", "is_cross_division": false, "version": 1 }),
        )
        .await;

    assert_eq!(same.status(), StatusCode::OK);
    assert_eq!(body_json(same).await["version"], 1);
    assert!(
        audit_rows(&app, "admin_accounts.position_update")
            .await
            .is_empty()
    );
}

#[sqlx::test]
async fn a_position_edit_is_refused_when_stale_taken_unknown_or_of_the_system(pool: PgPool) {
    // OR2, OR8, OR9, AB2.
    let app = TestApp::new(pool.clone()).await;
    let token = root(&app).await;
    let id = create(&app, &token, "Staff").await;
    create(&app, &token, "Manager").await;
    let system: Uuid = sqlx::query_scalar("SELECT id FROM admin_positions WHERE is_system")
        .fetch_one(&pool)
        .await
        .unwrap();
    let patch = |id: Uuid, body: Value| {
        let (app, token) = (&app, &token);
        async move { code_of(app.patch_json(&uri(id), Some(token), &body).await).await }
    };

    let stale = patch(id, json!({ "name": "Kepala", "version": 9 })).await;
    let taken = patch(id, json!({ "name": "manager", "version": 1 })).await;
    let of_system = patch(system, json!({ "name": "Kepala", "version": 1 })).await;
    let unknown = patch(Uuid::now_v7(), json!({ "name": "Kepala", "version": 1 })).await;

    assert_eq!(stale, (StatusCode::CONFLICT, "stale_version".into()));
    assert_eq!(taken, (StatusCode::CONFLICT, "name_taken".into()));
    assert_eq!(of_system, (StatusCode::CONFLICT, "system_record".into()));
    assert_eq!(unknown, (StatusCode::NOT_FOUND, "not_found".into()));
    for body in [
        json!({ "version": 1 }),
        json!({ "name": "   ", "version": 1 }),
        json!({ "name": "Kepala" }),
        json!({ "name": "Kepala", "version": 0 }),
    ] {
        let res = app.patch_json(&uri(id), Some(&token), &body).await;
        assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    }
    assert_eq!(
        ranks(&pool).await,
        ranked(&[("Staff", 1, 1), ("Manager", 2, 1)])
    );
}

#[sqlx::test]
async fn a_new_order_ranks_every_position_and_versions_only_the_moved(pool: PgPool) {
    // OR7, OR10, AC6.
    let app = TestApp::new(pool.clone()).await;
    let token = root(&app).await;
    let ids = four(&app, &token).await;

    let res = app
        .put_json(
            ORDER_URI,
            Some(&token),
            &order_of(&pool, &[ids[0], ids[2], ids[1], ids[3]]).await,
        )
        .await;

    assert_eq!(res.status(), StatusCode::OK);
    let body = body_json(res).await;
    assert_eq!(body["items"][1]["name"], "C");
    assert_eq!(body["items"][1]["rank"], 2);
    assert_eq!(
        ranks(&pool).await,
        ranked(&[("A", 1, 1), ("C", 2, 2), ("B", 3, 2), ("D", 4, 1)])
    );
    let audit = audit_rows(&app, "admin_accounts.position_order").await;
    assert_eq!(audit.len(), 1);
    assert_eq!(audit[0]["before"]["order"], json!(["A", "B", "C", "D"]));
    assert_eq!(audit[0]["after"]["order"], json!(["A", "C", "B", "D"]));
}

#[sqlx::test]
async fn the_order_it_already_has_writes_nothing(pool: PgPool) {
    // OR9.
    let app = TestApp::new(pool.clone()).await;
    let token = root(&app).await;
    let ids = four(&app, &token).await;

    let res = app
        .put_json(ORDER_URI, Some(&token), &order_of(&pool, &ids).await)
        .await;

    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(ranks(&pool).await[3], ("D".to_owned(), 4, 1));
    assert!(
        audit_rows(&app, "admin_accounts.position_order")
            .await
            .is_empty()
    );
}

#[sqlx::test]
async fn an_order_of_another_set_or_with_a_repeat_changes_nothing(pool: PgPool) {
    // OR7, AB6.
    let app = TestApp::new(pool.clone()).await;
    let token = root(&app).await;
    let ids = four(&app, &token).await;
    let system: Uuid = sqlx::query_scalar("SELECT id FROM admin_positions WHERE is_system")
        .fetch_one(&pool)
        .await
        .unwrap();
    let stale_sets = [
        vec![ids[3], ids[2], ids[1]],
        vec![ids[3], ids[2], ids[1], Uuid::now_v7()],
        vec![ids[3], ids[2], ids[1], system],
        vec![ids[3], ids[2], ids[1], ids[0], system],
    ];

    for set in stale_sets {
        let body = order_of(&pool, &set).await;
        let res = app.put_json(ORDER_URI, Some(&token), &body).await;
        assert_eq!(
            code_of(res).await,
            (StatusCode::CONFLICT, "order_stale".into()),
            "{body}"
        );
    }
    let repeated = app
        .put_json(
            ORDER_URI,
            Some(&token),
            &order_of(&pool, &[ids[3], ids[2], ids[1], ids[1]]).await,
        )
        .await;
    for body in [
        json!({ "ids": ids }),
        json!({ "positions": [{ "id": ids[0] }] }),
        json!({ "positions": [{ "id": ids[0], "version": 0 }] }),
    ] {
        let res = app.put_json(ORDER_URI, Some(&token), &body).await;
        assert!(res.status().is_client_error(), "{body}");
        assert_ne!(res.status(), StatusCode::CONFLICT, "{body}");
    }
    assert_eq!(repeated.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        ranks(&pool).await,
        ranked(&[("A", 1, 1), ("B", 2, 1), ("C", 3, 1), ("D", 4, 1)])
    );
}

#[sqlx::test]
async fn an_order_from_an_old_list_of_the_same_set_is_order_stale(pool: PgPool) {
    // OR7, AC6, D12: two actors read the same list; the second save must not win silently.
    let app = TestApp::new(pool.clone()).await;
    let token = root(&app).await;
    let second = app.admin_token("two@example.com", true, &[]).await;
    let ids = four(&app, &token).await;
    let first_body = order_of(&pool, &[ids[1], ids[0], ids[2], ids[3]]).await;
    let old_body = order_of(&pool, &[ids[0], ids[1], ids[3], ids[2]]).await;

    let first = app.put_json(ORDER_URI, Some(&token), &first_body).await;
    let late = app.put_json(ORDER_URI, Some(&second), &old_body).await;

    assert_eq!(first.status(), StatusCode::OK);
    assert_eq!(
        code_of(late).await,
        (StatusCode::CONFLICT, "order_stale".into())
    );
    assert_eq!(
        ranks(&pool).await,
        ranked(&[("B", 1, 2), ("A", 2, 2), ("C", 3, 1), ("D", 4, 1)])
    );
    assert_eq!(
        audit_rows(&app, "admin_accounts.position_order")
            .await
            .len(),
        1
    );
}

#[sqlx::test]
async fn ten_parallel_orders_leave_one_of_them_and_ranks_1_to_n(pool: PgPool) {
    // AB3, OR7, T07: every order was made from the same list, so only the first one wins.
    let app = TestApp::new(pool.clone()).await;
    let token = root(&app).await;
    let ids = four(&app, &token).await;
    let orders: Vec<Vec<usize>> = vec![
        vec![1, 0, 2, 3],
        vec![2, 0, 1, 3],
        vec![3, 0, 1, 2],
        vec![1, 2, 0, 3],
        vec![3, 2, 1, 0],
        vec![0, 3, 2, 1],
        vec![2, 3, 0, 1],
        vec![1, 3, 0, 2],
        vec![3, 1, 2, 0],
        vec![0, 2, 3, 1],
    ];

    let mut bodies = Vec::new();
    for order in &orders {
        let picked: Vec<Uuid> = order.iter().map(|i| ids[*i]).collect();
        bodies.push(order_of(&pool, &picked).await);
    }

    let results = tokio::time::timeout(
        std::time::Duration::from_secs(30),
        join_all(bodies.iter().map(|body| {
            let (app, token) = (&app, &token);
            async move { app.put_json(ORDER_URI, Some(token), body).await }
        })),
    )
    .await
    .unwrap();

    let statuses: Vec<StatusCode> = results.iter().map(Response::status).collect();
    assert_eq!(
        statuses.iter().filter(|s| **s == StatusCode::OK).count(),
        1,
        "{statuses:?}"
    );
    assert_eq!(
        statuses
            .iter()
            .filter(|s| **s == StatusCode::CONFLICT)
            .count(),
        9,
        "{statuses:?}"
    );
    let after = ranks(&pool).await;
    let numbers: Vec<i32> = after.iter().map(|row| row.1).collect();
    assert_eq!(numbers, [1, 2, 3, 4]);
    let names = ["A", "B", "C", "D"];
    let got: Vec<&str> = after.iter().map(|row| row.0.as_str()).collect();
    assert!(
        orders
            .iter()
            .any(|order| order.iter().map(|i| names[*i]).collect::<Vec<_>>() == got),
        "{got:?}"
    );
}

#[sqlx::test]
async fn parallel_creates_and_orders_keep_ranks_1_to_n(pool: PgPool) {
    // OR7, D14: the structure lock keeps the ranks free of a double.
    let app = TestApp::new(pool.clone()).await;
    let token = root(&app).await;
    let ids = four(&app, &token).await;
    let order = order_of(&pool, &[ids[3], ids[2], ids[1], ids[0]]).await;

    let creates = join_all((0..5).map(|n| {
        let (app, token) = (&app, &token);
        async move {
            app.post_json(URI, Some(token), &json!({ "name": format!("N{n}") }))
                .await
                .status()
        }
    }));
    let orders = join_all((0..5).map(|_| {
        let (app, token, order) = (&app, &token, &order);
        async move { app.put_json(ORDER_URI, Some(token), order).await.status() }
    }));
    let (created, ordered) = tokio::time::timeout(std::time::Duration::from_secs(30), async {
        tokio::join!(creates, orders)
    })
    .await
    .unwrap();

    assert!(
        created.iter().all(|s| *s == StatusCode::CREATED),
        "{created:?}"
    );
    assert!(
        ordered
            .iter()
            .all(|s| *s == StatusCode::OK || *s == StatusCode::CONFLICT),
        "{ordered:?}"
    );
    let numbers: Vec<i32> = ranks(&pool).await.iter().map(|row| row.1).collect();
    assert_eq!(numbers, (1..=9).collect::<Vec<_>>());
}

#[sqlx::test]
async fn a_deleted_position_closes_the_gap_and_keeps_its_values_in_the_audit(pool: PgPool) {
    // OR4, OR7, OR10.
    let app = TestApp::new(pool.clone()).await;
    let token = root(&app).await;
    let ids = four(&app, &token).await;

    let res = app.delete(&uri(ids[1]), Some(&token)).await;

    assert_eq!(res.status(), StatusCode::NO_CONTENT);
    assert_eq!(
        ranks(&pool).await,
        ranked(&[("A", 1, 1), ("C", 2, 2), ("D", 3, 2)])
    );
    let audit = audit_rows(&app, "admin_accounts.position_delete").await;
    assert_eq!(audit.len(), 1);
    assert_eq!(
        audit[0]["before"],
        json!({ "name": "B", "rank": 2, "is_cross_division": false, "order": ["A", "B", "C", "D"] })
    );
    assert_eq!(audit[0]["after"], json!({ "order": ["A", "C", "D"] }));
}

#[sqlx::test]
async fn a_used_system_or_unknown_position_is_not_deleted(pool: PgPool) {
    // OR4, OR8, AB2.
    let app = TestApp::new(pool.clone()).await;
    let token = root(&app).await;
    let role = app.seed_role("Exam", "Proctor").await;
    let used: Uuid = sqlx::query_scalar("SELECT position_id FROM admin_roles WHERE id = $1")
        .bind(role)
        .fetch_one(&pool)
        .await
        .unwrap();
    let system: Uuid = sqlx::query_scalar("SELECT id FROM admin_positions WHERE is_system")
        .fetch_one(&pool)
        .await
        .unwrap();
    let delete = |id: Uuid| {
        let (app, token) = (&app, &token);
        async move { code_of(app.delete(&uri(id), Some(token)).await).await }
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
    assert_eq!(ranks(&pool).await, ranked(&[("Proctor", 1, 1)]));
    assert!(
        audit_rows(&app, "admin_accounts.position_delete")
            .await
            .is_empty()
    );
}
