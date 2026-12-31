use axum::extract::DefaultBodyLimit;
use utoipa_axum::{router::OpenApiRouter, routes};

use super::handlers;
use crate::state::AppState;

/// The bodies of this module are a few short fields (S06).
const BODY_LIMIT_BYTES: usize = 8 * 1024;

/// Mounted at `/portal` (ADR 0005). One `routes!` per distinct path.
pub(crate) fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(handlers::portal_create_tenant))
        .routes(routes!(handlers::portal_my_tenants))
        .routes(routes!(handlers::portal_switch_tenant))
        .routes(routes!(
            handlers::portal_get_tenant,
            handlers::portal_update_tenant
        ))
        .routes(routes!(handlers::portal_region_options))
        .routes(routes!(handlers::closing::portal_close_tenant))
        .routes(routes!(handlers::closing::portal_reopen_tenant))
        .routes(routes!(handlers::members::portal_list_members))
        .routes(routes!(handlers::members::portal_change_member_roles))
        .routes(routes!(handlers::members::portal_remove_member))
        .routes(routes!(handlers::members::portal_leave_tenant))
        .routes(routes!(
            handlers::invitations::portal_list_invitations,
            handlers::invitations::portal_invite
        ))
        .routes(routes!(handlers::invitations::portal_resend_invitation))
        .routes(routes!(handlers::invitations::portal_withdraw_invitation))
        .routes(routes!(handlers::invitations::portal_my_invitations))
        .routes(routes!(handlers::invitations::portal_my_invitation))
        .routes(routes!(handlers::invitations::portal_accept_invitation))
        .routes(routes!(handlers::invitations::portal_decline_invitation))
        .layer(DefaultBodyLimit::max(BODY_LIMIT_BYTES))
}
