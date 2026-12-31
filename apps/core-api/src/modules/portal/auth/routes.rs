use axum::extract::DefaultBodyLimit;
use utoipa_axum::{router::OpenApiRouter, routes};

use super::handlers;
use crate::state::AppState;

/// Largest body of the routes that take a password (S06).
const PASSWORD_BODY_LIMIT_BYTES: usize = 8 * 1024;

/// Mounted at `/portal` (ADR 0005). One `routes!` per distinct path.
pub(crate) fn router() -> OpenApiRouter<AppState> {
    let password_routes = OpenApiRouter::new()
        .routes(routes!(handlers::portal_login))
        .routes(routes!(handlers::portal_change_password))
        .layer(DefaultBodyLimit::max(PASSWORD_BODY_LIMIT_BYTES));
    OpenApiRouter::new()
        .routes(routes!(handlers::portal_logout))
        .routes(routes!(handlers::portal_me))
        .routes(routes!(handlers::portal_list_sessions))
        .routes(routes!(handlers::portal_revoke_session))
        .merge(password_routes)
}
