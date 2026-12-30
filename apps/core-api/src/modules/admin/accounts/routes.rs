use axum::extract::DefaultBodyLimit;
use utoipa_axum::{router::OpenApiRouter, routes};

use super::handlers::{accounts, divisions, options, organization, positions, roles};
use crate::state::AppState;

/// Largest body of the routes that take a password (S06), like admin-auth.
const PASSWORD_BODY_LIMIT_BYTES: usize = 8 * 1024;

/// Mounted at `/admin` (ADR 0005). One `routes!` per distinct path.
pub(crate) fn router() -> OpenApiRouter<AppState> {
    let password_routes = OpenApiRouter::new()
        .routes(routes!(accounts::list_accounts, accounts::create_account))
        .routes(routes!(accounts::reset_account_password))
        .layer(DefaultBodyLimit::max(PASSWORD_BODY_LIMIT_BYTES));
    OpenApiRouter::new()
        .routes(routes!(accounts::get_account, accounts::update_account))
        .routes(routes!(accounts::move_account))
        .routes(routes!(accounts::suspend_account))
        .routes(routes!(accounts::reactivate_account))
        .routes(routes!(accounts::unlock_account))
        .routes(routes!(accounts::revoke_account_sessions))
        .routes(routes!(accounts::reset_account_mfa))
        .routes(routes!(roles::list_permissions))
        .routes(routes!(options::role_options))
        .routes(routes!(organization::get_organization))
        .routes(routes!(divisions::create_division))
        .routes(routes!(
            divisions::update_division,
            divisions::delete_division
        ))
        .routes(routes!(divisions::hide_division))
        .routes(routes!(divisions::show_division))
        .routes(routes!(
            positions::list_positions,
            positions::create_position
        ))
        .routes(routes!(positions::set_position_order))
        .routes(routes!(
            positions::update_position,
            positions::delete_position
        ))
        .routes(routes!(roles::create_role))
        .routes(routes!(roles::get_role, roles::delete_role))
        .routes(routes!(roles::set_role_permissions))
        .merge(password_routes)
}
