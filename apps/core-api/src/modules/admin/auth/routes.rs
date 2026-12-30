use axum::extract::DefaultBodyLimit;
use utoipa_axum::{router::OpenApiRouter, routes};

use super::handlers;
use crate::state::AppState;

/// Largest body of the routes that take a password or a code (S06). Far below the global 1 MiB limit, so a
/// large body is refused before parsing or hashing.
const PASSWORD_BODY_LIMIT_BYTES: usize = 8 * 1024;

/// Mounted at `/admin` (ADR 0005). One `routes!` per distinct path.
pub(crate) fn router() -> OpenApiRouter<AppState> {
    let password_routes = OpenApiRouter::new()
        .routes(routes!(handlers::login))
        .routes(routes!(handlers::verify_mfa))
        .routes(routes!(handlers::change_password))
        .routes(routes!(handlers::confirm_mfa))
        .routes(routes!(handlers::renew_recovery_codes))
        .layer(DefaultBodyLimit::max(PASSWORD_BODY_LIMIT_BYTES));
    OpenApiRouter::new()
        .routes(routes!(handlers::logout))
        .routes(routes!(handlers::me))
        .routes(routes!(handlers::enroll_mfa))
        .routes(routes!(handlers::list_sessions))
        .routes(routes!(handlers::revoke_session))
        .merge(password_routes)
}
