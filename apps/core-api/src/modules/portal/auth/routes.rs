use axum::extract::DefaultBodyLimit;
use utoipa_axum::{router::OpenApiRouter, routes};

use super::handlers;
use crate::state::AppState;

/// Largest body of the routes that take a password, and of every public route of the BFF (S06).
const PASSWORD_BODY_LIMIT_BYTES: usize = 8 * 1024;

/// Mounted at `/portal` (ADR 0005). One `routes!` per distinct path.
pub(crate) fn router() -> OpenApiRouter<AppState> {
    let password_routes = OpenApiRouter::new()
        .routes(routes!(handlers::portal_login))
        .routes(routes!(handlers::portal_change_password))
        .routes(routes!(handlers::google::portal_start_google))
        .routes(routes!(handlers::google::portal_finish_google))
        .routes(routes!(handlers::google::portal_link_google))
        .routes(routes!(handlers::links::portal_start_registration))
        .routes(routes!(handlers::links::portal_open_registration))
        .routes(routes!(handlers::links::portal_confirm_registration))
        .routes(routes!(handlers::links::portal_start_password_reset))
        .routes(routes!(handlers::links::portal_open_password_reset))
        .routes(routes!(handlers::links::portal_reset_password))
        .layer(DefaultBodyLimit::max(PASSWORD_BODY_LIMIT_BYTES));
    OpenApiRouter::new()
        .routes(routes!(handlers::portal_logout))
        .routes(routes!(handlers::portal_me))
        .routes(routes!(handlers::portal_list_sessions))
        .routes(routes!(handlers::portal_revoke_session))
        .merge(password_routes)
}
