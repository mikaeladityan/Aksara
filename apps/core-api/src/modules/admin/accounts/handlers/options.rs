//! The options endpoint: a choice for a form of another module (S27, BR25).

use axum::{Json, extract::State};

use super::TAG;
use crate::{
    modules::admin::accounts::service::AdminAccountsService,
    permission::{Actor, Reference, require_reference},
};
use platform::{
    ValidatedQuery,
    error::{AppError, ErrorBody},
    options::{OptionList, OptionQuery},
};

/// Roles of active Divisions as choices for a form: id, label "<Division> · <Position>", and the path
/// of the parent Divisions as hint.
#[utoipa::path(
    get, path = "/roles/options", tag = TAG, operation_id = "admin_role_options",
    security(("bearer" = [])),
    extensions(("x-reference" = json!("role"))),
    params(OptionQuery),
    responses(
        (status = 200, body = OptionList),
        (status = 400, body = ErrorBody, description = "Malformed query"),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody, description = "No key of the actor opens this choice, or `password_change_required`"),
        (status = 422, body = ErrorBody),
        (status = 429, body = ErrorBody, headers(("retry-after" = String, description = "Seconds to wait")), description = "More than 300 requests in one minute"),
        (status = 503, body = ErrorBody, description = "Rate limit store unavailable"),
        (status = 504, body = ErrorBody, description = "The query ran longer than the list statement timeout"),
    ),
)]
pub(in crate::modules::admin::accounts) async fn role_options(
    actor: Actor,
    State(service): State<AdminAccountsService>,
    ValidatedQuery(query): ValidatedQuery<OptionQuery>,
) -> Result<Json<OptionList>, AppError> {
    require_reference(&actor, Reference::Role)?;
    let items = service.role_options(&actor, &query.into()).await?;
    Ok(Json(OptionList { items }))
}
