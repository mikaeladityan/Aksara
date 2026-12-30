# Integration Test Helpers — `apps/core-api/tests/it/common/mod.rs`

All integration tests build into one binary, `tests/it/main.rs`, which declares `mod common;` and one
`mod <feature>_http;` per file. A test file starts with `use crate::common;`. One binary links once:
a binary per file links every dependency again and costs about 25 MB each.

Read the file before you write a test. What it gives:

| Helper | Use |
|---|---|
| `TestApp::new(pool)` | The real router on the test database and the test Redis. Each app has its own in-memory limit store, so tests never share a counter |
| `TestApp::with_limiter(pool, store)` | Another limit store. `BrokenStore` makes sign-in fail closed |
| `app.pool()`, `app.app_pool()` | The owner pool for fixtures and assertions; the pool of the app, which runs as `aksara_app` |
| `app.seed_admin(email, all_permissions, keys)` | An active `Account` with these raw key rows. Its password is `ADMIN_PASSWORD` |
| `app.session_token(account)` | A live session as an access token |
| `app.admin_token(email, all_permissions, keys)` | Both steps: a non-system actor with exactly these keys |
| `app.get`, `delete`, `post_json`, `put_json`, `patch_json`, `send` | Requests; the token is optional, so a 401 test passes `None` |
| `body_json(res)` | The answer as JSON |

`crates/platform/src/test_support.rs` holds `count_queries`, `one_connection_pool`,
`runtime_role_pool`, `one_connection_runtime_role_pool`, and `redis_url`. Module tests and `tests/it` use
the same functions.

There is no token for a system actor: `Actor::system()` is for jobs only. A helper for a Portal token comes
with Portal sign-in.

## Pattern for one endpoint

Use `app.admin_token(..)` for a non-system actor with exact keys (`backend-auth` checklist C). The
real code is in `apps/core-api/tests/it/common/mod.rs`. `TestApp::new` gives every app its own
in-memory login limit store, so tests never share the Redis counters.

```rust
#[sqlx::test]
async fn delete_package_requires_delete_permission(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let writer = app.admin_token("user@example.com", false, &[Permission::EventPackagesWrite.key()]).await;
    let created = common::body_json(app.post_json(URL, Some(&writer), &body()).await).await;
    let id = created["id"].as_str().unwrap();

    let res = app.delete(&format!("{URL}/{id}"), Some(&writer)).await;

    assert_eq!(res.status(), StatusCode::FORBIDDEN);
}
```
