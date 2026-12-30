//! Session authentication for `/admin/*` (S20, S25).
//!
//! The token only names a session. The session, the `Account`, and the permission keys come from
//! Postgres on every request, so a revoke, a suspension, or a permission change applies at once.

use axum::{
    extract::{FromRequestParts, Request, State},
    http::{Method, StatusCode, header::AUTHORIZATION, request::Parts},
    middleware::Next,
    response::Response,
};
use uuid::Uuid;

use super::{model::SessionContext, service::AdminAuthService};
use crate::permission::Actor;
use platform::error::AppError;

/// Request extension set by `authenticate_admin`: the caller, the session that made the request,
/// and what the session query loaded.
#[derive(Debug, Clone)]
pub(super) struct AdminSession {
    pub actor: Actor,
    pub session_id: Uuid,
    pub context: SessionContext,
}

impl<S: Send + Sync> FromRequestParts<S> for AdminSession {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        parts
            .extensions
            .get::<Self>()
            .cloned()
            .ok_or(AppError::Unauthorized)
    }
}

/// BR2: the three routes a reset `Account` may call (login is public and has no session). One
/// allowlist, matched on the method and the exact path, so a new route is closed by default.
fn is_open_while_reset(request: &Request) -> bool {
    matches!(
        (request.method(), request.uri().path()),
        (&Method::GET, "/admin/me") | (&Method::POST, "/admin/me/password" | "/admin/auth/logout")
    )
}

/// BR26: what an `Account` without MFA may call: the routes above and the two enrollment steps.
fn is_open_while_not_enrolled(request: &Request) -> bool {
    is_open_while_reset(request)
        || matches!(
            (request.method(), request.uri().path()),
            (
                &Method::POST,
                "/admin/me/mfa/enrollment" | "/admin/me/mfa/confirm"
            )
        )
}

fn mfa_enrollment_required() -> AppError {
    AppError::Coded {
        status: StatusCode::FORBIDDEN,
        code: "mfa_enrollment_required",
        message: "turn on MFA first".to_owned(),
        details: None,
    }
}

/// Verifies the bearer token of a request under `/admin` and stores the `Actor` and the
/// `AdminSession` in the request. A request without an `Authorization` header continues; a handler
/// that extracts `Actor` rejects it with 401. A bad header, a bad token, or a dead session is 401
/// on every `/admin` route, the public login included. Other paths are not touched (S20).
pub(crate) async fn authenticate_admin(
    State(service): State<AdminAuthService>,
    mut request: Request,
    next: Next,
) -> Result<Response, AppError> {
    let path = request.uri().path();
    if path != "/admin" && !path.starts_with("/admin/") {
        return Ok(next.run(request).await);
    }
    if let Some(value) = request.headers().get(AUTHORIZATION) {
        let token = value
            .to_str()
            .ok()
            .and_then(|v| v.strip_prefix("Bearer "))
            .ok_or(AppError::Unauthorized)?;
        let session = service.authenticate(token).await?;
        if session.context.password_reset_required && !is_open_while_reset(&request) {
            return Err(AppError::PasswordChangeRequired);
        }
        if !session.context.mfa_enrolled && !is_open_while_not_enrolled(&request) {
            return Err(mfa_enrollment_required());
        }
        request.extensions_mut().insert(session.actor.clone());
        request.extensions_mut().insert(session);
    }
    Ok(next.run(request).await)
}

#[cfg(test)]
mod tests {
    use axum::{
        Json, Router,
        body::Body,
        http::{Request, StatusCode, header::AUTHORIZATION},
        middleware,
        routing::get,
    };
    use sqlx::PgPool;
    use time::{Duration, OffsetDateTime};
    use tower::ServiceExt;
    use uuid::Uuid;

    use super::{AdminSession, authenticate_admin};
    use crate::{
        modules::admin::auth::{
            repository::revoke_session,
            service::AdminAuthService,
            test_support::{
                age_session, enroll, seed_account, seed_session, seed_spare_super_admin, service,
                tokens,
            },
        },
        permission::Actor,
    };
    use platform::{auth::TokenCodec, test_support::count_queries};

    /// Routes under `/admin` behind the real middleware. `/admin/private` extracts the session;
    /// `/admin/public` extracts nothing, like the login route. `/other` is outside `/admin`.
    fn app(svc: &AdminAuthService) -> Router {
        Router::new()
            .route(
                "/admin/private",
                get(|_actor: Actor, session: AdminSession| async move {
                    Json(serde_json::json!({
                        "account_id": session.context.account_id,
                        "session_id": session.session_id,
                        "keys": session.context.permission_keys,
                    }))
                }),
            )
            .route("/admin/public", get(|| async { "public" }))
            .route("/other", get(|| async { "other" }))
            .layer(middleware::from_fn_with_state(
                svc.clone(),
                authenticate_admin,
            ))
    }

    async fn call(app: &Router, path: &str, authorization: Option<&str>) -> (StatusCode, String) {
        let mut request = Request::builder().uri(path);
        if let Some(value) = authorization {
            request = request.header(AUTHORIZATION, value);
        }
        let response = app
            .clone()
            .oneshot(request.body(Body::empty()).unwrap())
            .await
            .unwrap();
        let status = response.status();
        let body = axum::body::to_bytes(response.into_body(), 8192)
            .await
            .unwrap();
        (status, String::from_utf8_lossy(&body).into_owned())
    }

    fn bearer(sid: Uuid) -> String {
        let now = OffsetDateTime::now_utc();
        let token = tokens().issue(sid, now, now + Duration::hours(8)).unwrap();
        format!("Bearer {token}")
    }

    #[sqlx::test]
    async fn a_live_session_reaches_the_handler_with_its_account_and_raw_keys(pool: PgPool) {
        let seed = seed_account(&pool, "a@example.com", &["m_one:read", "gone:old"], false).await;
        enroll(&pool, seed.account_id).await;
        let sid = seed_session(&pool, seed.account_id).await;

        let (status, body) =
            call(&app(&service(&pool)), "/admin/private", Some(&bearer(sid))).await;

        assert_eq!(status, StatusCode::OK, "{body}");
        let json: serde_json::Value = serde_json::from_str(&body).unwrap();
        assert_eq!(json["account_id"], seed.account_id.to_string());
        assert_eq!(json["session_id"], sid.to_string());
        assert_eq!(json["keys"], serde_json::json!(["gone:old", "m_one:read"]));
    }

    #[sqlx::test]
    async fn no_token_is_401_at_the_actor_extractor_and_a_public_route_still_works(pool: PgPool) {
        let svc = service(&pool);

        assert_eq!(
            call(&app(&svc), "/admin/private", None).await.0,
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            call(&app(&svc), "/admin/public", None).await.0,
            StatusCode::OK
        );
    }

    #[sqlx::test]
    async fn a_bad_authorization_header_is_401_even_on_a_public_admin_route(pool: PgPool) {
        let svc = service(&pool);
        let sid = Uuid::now_v7();

        for header in [
            "Basic dXNlcjpwYXNz",
            "Bearer ",
            "Bearer garbage",
            "bearer x",
            bearer(sid).trim_start_matches("Bearer "),
        ] {
            let (status, _) = call(&app(&svc), "/admin/public", Some(header)).await;
            assert_eq!(status, StatusCode::UNAUTHORIZED, "{header}");
        }
    }

    #[sqlx::test]
    async fn a_token_for_a_session_that_does_not_exist_is_401(pool: PgPool) {
        let (status, _) = call(
            &app(&service(&pool)),
            "/admin/private",
            Some(&bearer(Uuid::now_v7())),
        )
        .await;

        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }

    #[sqlx::test]
    async fn a_token_of_another_audience_key_or_age_is_401(pool: PgPool) {
        // AB3: only the admin audience, the right key, and an unexpired token pass.
        let seed = seed_account(&pool, "a@example.com", &[], false).await;
        enroll(&pool, seed.account_id).await;
        let sid = seed_session(&pool, seed.account_id).await;
        let now = OffsetDateTime::now_utc();
        let other_key = TokenCodec::new(&secrecy::SecretString::from(
            "ffeeddccbbaa99887766554433221100ffeeddccbbaa99887766554433221100".to_owned(),
        ))
        .unwrap();
        let wrong_key = other_key.issue(sid, now, now + Duration::hours(8)).unwrap();
        let expired = tokens()
            .issue(sid, now - Duration::hours(9), now - Duration::hours(1))
            .unwrap();
        let svc = service(&pool);

        for token in [wrong_key, expired] {
            let (status, _) = call(
                &app(&svc),
                "/admin/private",
                Some(&format!("Bearer {token}")),
            )
            .await;
            assert_eq!(status, StatusCode::UNAUTHORIZED);
        }
    }

    #[sqlx::test]
    async fn a_revoked_session_is_401_at_once(pool: PgPool) {
        // AB4
        let seed = seed_account(&pool, "a@example.com", &[], false).await;
        enroll(&pool, seed.account_id).await;
        let sid = seed_session(&pool, seed.account_id).await;
        let svc = service(&pool);
        assert_eq!(
            call(&app(&svc), "/admin/private", Some(&bearer(sid)))
                .await
                .0,
            StatusCode::OK
        );

        revoke_session(&pool, seed.account_id, sid).await.unwrap();

        assert_eq!(
            call(&app(&svc), "/admin/private", Some(&bearer(sid)))
                .await
                .0,
            StatusCode::UNAUTHORIZED
        );
    }

    #[sqlx::test]
    async fn a_suspended_account_is_401_with_a_valid_token(pool: PgPool) {
        // AB9 / BR10
        seed_spare_super_admin(&pool).await;
        let seed = seed_account(&pool, "a@example.com", &[], false).await;
        enroll(&pool, seed.account_id).await;
        let sid = seed_session(&pool, seed.account_id).await;
        sqlx::query("UPDATE admin_accounts SET status = 'suspended' WHERE id = $1")
            .bind(seed.account_id)
            .execute(&pool)
            .await
            .unwrap();

        let (status, _) = call(&app(&service(&pool)), "/admin/private", Some(&bearer(sid))).await;

        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }

    #[sqlx::test]
    async fn an_idle_session_expires_and_an_active_one_is_touched(pool: PgPool) {
        // AB10 / BR6
        let seed = seed_account(&pool, "a@example.com", &[], false).await;
        enroll(&pool, seed.account_id).await;
        let idle = seed_session(&pool, seed.account_id).await;
        let stale = seed_session(&pool, seed.account_id).await;
        let fresh = seed_session(&pool, seed.account_id).await;
        age_session(&pool, idle, "3 hours", "31 minutes", "5 hours").await;
        age_session(&pool, stale, "3 hours", "5 minutes", "5 hours").await;
        let svc = service(&pool);

        assert_eq!(
            call(&app(&svc), "/admin/private", Some(&bearer(idle)))
                .await
                .0,
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            call(&app(&svc), "/admin/private", Some(&bearer(stale)))
                .await
                .0,
            StatusCode::OK
        );
        assert_eq!(
            call(&app(&svc), "/admin/private", Some(&bearer(fresh)))
                .await
                .0,
            StatusCode::OK
        );

        let seen = |sid: Uuid| {
            let pool = pool.clone();
            async move {
                sqlx::query_scalar::<_, bool>("SELECT last_seen_at > now() - interval '1 minute' FROM admin_sessions WHERE id = $1")
                    .bind(sid)
                    .fetch_one(&pool)
                    .await
                    .unwrap()
            }
        };
        assert!(seen(stale).await, "a stale session is touched");
    }

    #[sqlx::test]
    async fn a_removed_permission_row_shows_on_the_next_request(pool: PgPool) {
        // AB5 at the middleware level, raw keys (plan N7).
        let seed = seed_account(
            &pool,
            "a@example.com",
            &["a_mod:read", "a_mod:write"],
            false,
        )
        .await;
        enroll(&pool, seed.account_id).await;
        let sid = seed_session(&pool, seed.account_id).await;
        let svc = service(&pool);
        let (_, before) = call(&app(&svc), "/admin/private", Some(&bearer(sid))).await;
        sqlx::query("DELETE FROM admin_role_permissions WHERE permission_key = 'a_mod:write'")
            .execute(&pool)
            .await
            .unwrap();

        let (_, after) = call(&app(&svc), "/admin/private", Some(&bearer(sid))).await;

        assert!(before.contains("a_mod:write"));
        assert!(!after.contains("a_mod:write") && after.contains("a_mod:read"));
    }

    #[sqlx::test]
    async fn a_route_outside_admin_ignores_the_authorization_header(pool: PgPool) {
        // S20: the admin middleware acts on `/admin` only.
        let (status, body) = call(&app(&service(&pool)), "/other", Some("Bearer garbage")).await;

        assert_eq!((status, body.as_str()), (StatusCode::OK, "other"));
    }

    #[sqlx::test]
    async fn a_request_costs_at_most_two_statements_whatever_the_number_of_keys(pool: PgPool) {
        // T09: one statement for the session, plus the touch of a stale session.
        let few = seed_account(&pool, "few@example.com", &["m_one:read"], false).await;
        let many_keys: Vec<String> = (0..20).map(|i| format!("m_{i}:read")).collect();
        let many_refs: Vec<&str> = many_keys.iter().map(String::as_str).collect();
        let many = seed_account(&pool, "many@example.com", &many_refs, false).await;
        enroll(&pool, few.account_id).await;
        enroll(&pool, many.account_id).await;
        let sid_few = seed_session(&pool, few.account_id).await;
        let sid_many = seed_session(&pool, many.account_id).await;
        let svc = service(&pool);
        call(&app(&svc), "/admin/private", Some(&bearer(sid_few))).await; // warm up

        let (_, count_few) =
            count_queries(call(&app(&svc), "/admin/private", Some(&bearer(sid_few)))).await;
        let (_, count_many) =
            count_queries(call(&app(&svc), "/admin/private", Some(&bearer(sid_many)))).await;

        assert_eq!(count_few, 1);
        assert_eq!(count_many, count_few);
    }
}
