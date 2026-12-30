//! Account endpoints.

use axum::{Json, extract::State, http::StatusCode};
use secrecy::SecretString;
use uuid::Uuid;

use super::TAG;
use crate::{
    config::AdminBff,
    modules::admin::accounts::{
        dto::{
            AdminAccountDto, AdminAccountList, AdminAccountListQuery, AdminCreateAccountRequest,
            AdminMoveAccountRequest, AdminPasswordResetRequest, AdminReasonRequest,
            AdminUpdateAccountRequest, sort_of,
        },
        model::{AccountFilter, AccountSortKey},
        service::{AdminAccountsService, CreateAccount, ResetPassword},
    },
    permission::{Actor, Permission},
};
use platform::{
    ValidatedJson, ValidatedPath, ValidatedQuery, client_ip,
    error::{AppError, ErrorBody},
    pagination,
    search::trimmed_search,
};

type ClientIp = client_ip::ClientIp<AdminBff>;

/// List Accounts with Role, Position, and Division names, status, lock, last login, and live session count.
#[utoipa::path(
    get, path = "/accounts", tag = TAG, operation_id = "admin_list_accounts",
    security(("bearer" = [])),
    extensions(("x-permission" = json!("admin_accounts:read"))),
    params(AdminAccountListQuery),
    responses(
        (status = 200, body = AdminAccountList),
        (status = 400, body = ErrorBody, description = "Malformed query"),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody, description = "Missing `admin_accounts:read`, or `password_change_required`"),
        (status = 422, body = ErrorBody),
        (status = 504, body = ErrorBody, description = "The list query ran longer than the list statement timeout"),
    ),
)]
pub(in crate::modules::admin::accounts) async fn list_accounts(
    actor: Actor,
    State(service): State<AdminAccountsService>,
    ValidatedQuery(query): ValidatedQuery<AdminAccountListQuery>,
) -> Result<Json<AdminAccountList>, AppError> {
    actor.require(Permission::AdminAccountsRead)?;
    let sort = sort_of(query.sort, query.dir, AccountSortKey::Name);
    let filter = AccountFilter {
        q: trimmed_search(query.q),
        status: query.status.map(Into::into),
        role_id: query.role_id,
    };
    let limit = pagination::limit(query.limit);
    let page = service
        .list_accounts(&filter, sort, query.cursor.as_deref(), limit)
        .await?
        .map(AdminAccountDto::from);
    Ok(Json(AdminAccountList {
        items: page.items,
        next_cursor: page.next_cursor,
    }))
}

/// Create an Account with a first password (BR1).
#[utoipa::path(
    post, path = "/accounts", tag = TAG, operation_id = "admin_create_account",
    security(("bearer" = [])),
    extensions(("x-permission" = json!("admin_accounts:write"))),
    request_body = AdminCreateAccountRequest,
    responses(
        (status = 201, body = AdminAccountDto),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody, description = "Missing `admin_accounts:write`, `permission_not_held`, or `password_change_required`"),
        (status = 409, body = ErrorBody, description = "`email_taken` or `inactive`"),
        (status = 422, body = ErrorBody),
    ),
)]
pub(in crate::modules::admin::accounts) async fn create_account(
    actor: Actor,
    State(service): State<AdminAccountsService>,
    ValidatedJson(input): ValidatedJson<AdminCreateAccountRequest>,
) -> Result<(StatusCode, Json<AdminAccountDto>), AppError> {
    actor.require(Permission::AdminAccountsWrite)?;
    let input = CreateAccount {
        name: &input.name,
        email: &input.email,
        password: SecretString::from(input.password),
        role_id: input.role_id,
    };
    let row = service.create_account_with(&actor, input).await?;
    Ok((StatusCode::CREATED, Json(row.into())))
}

/// One Account.
#[utoipa::path(
    get, path = "/accounts/{id}", tag = TAG, operation_id = "admin_get_account",
    security(("bearer" = [])),
    extensions(("x-permission" = json!("admin_accounts:read"))),
    params(("id" = Uuid, Path, description = "Account id")),
    responses(
        (status = 200, body = AdminAccountDto),
        (status = 400, body = ErrorBody, description = "Malformed id"),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody, description = "Missing `admin_accounts:read`, or `password_change_required`"),
        (status = 404, body = ErrorBody),
    ),
)]
pub(in crate::modules::admin::accounts) async fn get_account(
    actor: Actor,
    State(service): State<AdminAccountsService>,
    ValidatedPath(id): ValidatedPath<Uuid>,
) -> Result<Json<AdminAccountDto>, AppError> {
    actor.require(Permission::AdminAccountsRead)?;
    Ok(Json(service.account(id).await?.into()))
}

/// Edit name and email.
#[utoipa::path(
    patch, path = "/accounts/{id}", tag = TAG, operation_id = "admin_update_account",
    security(("bearer" = [])),
    extensions(("x-permission" = json!("admin_accounts:write"))),
    params(("id" = Uuid, Path, description = "Account id")),
    request_body = AdminUpdateAccountRequest,
    responses(
        (status = 200, body = AdminAccountDto),
        (status = 400, body = ErrorBody, description = "Malformed id"),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody, description = "Missing `admin_accounts:write`, or `password_change_required`"),
        (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody, description = "`email_taken`, `own_account`, or `stale_version`"),
        (status = 422, body = ErrorBody),
    ),
)]
pub(in crate::modules::admin::accounts) async fn update_account(
    actor: Actor,
    State(service): State<AdminAccountsService>,
    ValidatedPath(id): ValidatedPath<Uuid>,
    ValidatedJson(input): ValidatedJson<AdminUpdateAccountRequest>,
) -> Result<Json<AdminAccountDto>, AppError> {
    actor.require(Permission::AdminAccountsWrite)?;
    let row = service
        .update_account(
            &actor,
            (id, input.version),
            input.name.as_deref(),
            input.email.as_deref(),
        )
        .await?;
    Ok(Json(row.into()))
}

/// Move an Account onto another Role, with a reason.
#[utoipa::path(
    post, path = "/accounts/{id}/role", tag = TAG, operation_id = "admin_move_account",
    security(("bearer" = [])),
    extensions(("x-permission" = json!("admin_accounts:write"))),
    params(("id" = Uuid, Path, description = "Account id")),
    request_body = AdminMoveAccountRequest,
    responses(
        (status = 200, body = AdminAccountDto),
        (status = 400, body = ErrorBody, description = "Malformed id"),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody, description = "Missing `admin_accounts:write`, `permission_not_held`, or `password_change_required`"),
        (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody, description = "`own_account`, `inactive`, `last_super_admin`, or `stale_version`"),
        (status = 422, body = ErrorBody),
    ),
)]
pub(in crate::modules::admin::accounts) async fn move_account(
    actor: Actor,
    State(service): State<AdminAccountsService>,
    ValidatedPath(id): ValidatedPath<Uuid>,
    ValidatedJson(input): ValidatedJson<AdminMoveAccountRequest>,
) -> Result<Json<AdminAccountDto>, AppError> {
    actor.require(Permission::AdminAccountsWrite)?;
    let row = service
        .move_account(&actor, (id, input.version), input.role_id, &input.reason)
        .await?;
    Ok(Json(row.into()))
}

/// Suspend an Account and revoke its sessions, with a reason.
#[utoipa::path(
    post, path = "/accounts/{id}/suspend", tag = TAG, operation_id = "admin_suspend_account",
    security(("bearer" = [])),
    extensions(("x-permission" = json!("admin_accounts:write"))),
    params(("id" = Uuid, Path, description = "Account id")),
    request_body = AdminReasonRequest,
    responses(
        (status = 200, body = AdminAccountDto),
        (status = 400, body = ErrorBody, description = "Malformed id"),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody, description = "Missing `admin_accounts:write`, or `password_change_required`"),
        (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody, description = "`own_account`, `last_super_admin`, or `invalid_state`"),
        (status = 422, body = ErrorBody),
    ),
)]
pub(in crate::modules::admin::accounts) async fn suspend_account(
    actor: Actor,
    State(service): State<AdminAccountsService>,
    ValidatedPath(id): ValidatedPath<Uuid>,
    ValidatedJson(input): ValidatedJson<AdminReasonRequest>,
) -> Result<Json<AdminAccountDto>, AppError> {
    actor.require(Permission::AdminAccountsWrite)?;
    let row = service.suspend_account(&actor, id, &input.reason).await?;
    Ok(Json(row.into()))
}

/// Set a suspended Account back to active, with a reason.
#[utoipa::path(
    post, path = "/accounts/{id}/reactivate", tag = TAG, operation_id = "admin_reactivate_account",
    security(("bearer" = [])),
    extensions(("x-permission" = json!("admin_accounts:write"))),
    params(("id" = Uuid, Path, description = "Account id")),
    request_body = AdminReasonRequest,
    responses(
        (status = 200, body = AdminAccountDto),
        (status = 400, body = ErrorBody, description = "Malformed id"),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody, description = "Missing `admin_accounts:write`, or `password_change_required`"),
        (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody, description = "`invalid_state`"),
        (status = 422, body = ErrorBody),
    ),
)]
pub(in crate::modules::admin::accounts) async fn reactivate_account(
    actor: Actor,
    State(service): State<AdminAccountsService>,
    ValidatedPath(id): ValidatedPath<Uuid>,
    ValidatedJson(input): ValidatedJson<AdminReasonRequest>,
) -> Result<Json<AdminAccountDto>, AppError> {
    actor.require(Permission::AdminAccountsWrite)?;
    let row = service
        .reactivate_account(&actor, id, &input.reason)
        .await?;
    Ok(Json(row.into()))
}

/// Clear the login lockout, with a reason.
#[utoipa::path(
    post, path = "/accounts/{id}/unlock", tag = TAG, operation_id = "admin_unlock_account",
    security(("bearer" = [])),
    extensions(("x-permission" = json!("admin_accounts:write"))),
    params(("id" = Uuid, Path, description = "Account id")),
    request_body = AdminReasonRequest,
    responses(
        (status = 200, body = AdminAccountDto),
        (status = 400, body = ErrorBody, description = "Malformed id"),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody, description = "Missing `admin_accounts:write`, or `password_change_required`"),
        (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody, description = "`own_account`"),
        (status = 422, body = ErrorBody),
    ),
)]
pub(in crate::modules::admin::accounts) async fn unlock_account(
    actor: Actor,
    State(service): State<AdminAccountsService>,
    ValidatedPath(id): ValidatedPath<Uuid>,
    ValidatedJson(input): ValidatedJson<AdminReasonRequest>,
) -> Result<Json<AdminAccountDto>, AppError> {
    actor.require(Permission::AdminAccountsWrite)?;
    let row = service.unlock_account(&actor, id, &input.reason).await?;
    Ok(Json(row.into()))
}

/// Set a temporary password, set the reset flag, and revoke every session, with a reason (BR3).
/// Rate limited (BR14).
#[utoipa::path(
    post, path = "/accounts/{id}/password-reset", tag = TAG, operation_id = "admin_reset_account_password",
    security(("bearer" = [])),
    extensions(("x-permission" = json!("admin_accounts:write"))),
    params(
        ("id" = Uuid, Path, description = "Account id"),
        ("x-bff-secret" = String, Header, description = "Service secret of the admin BFF. Without it the API ignores `x-client-ip`."),
        ("x-client-ip" = String, Header, description = "Client IP computed by the BFF, used for the per-IP reset limit."),
    ),
    request_body = AdminPasswordResetRequest,
    responses(
        (status = 200, body = AdminAccountDto),
        (status = 400, body = ErrorBody, description = "Malformed id"),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody, description = "Missing `admin_accounts:write`, or `password_change_required`"),
        (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody, description = "`own_account` or `last_super_admin`"),
        (status = 413, body = ErrorBody, description = "Body larger than 8 KiB"),
        (status = 422, body = ErrorBody),
        (status = 429, body = ErrorBody, headers(("retry-after" = String, description = "Seconds to wait")), description = "Per-actor or per-IP reset limit (BR14)"),
        (status = 503, body = ErrorBody, description = "Rate limit store unavailable; the reset fails closed"),
    ),
)]
pub(in crate::modules::admin::accounts) async fn reset_account_password(
    actor: Actor,
    State(service): State<AdminAccountsService>,
    ClientIp { ip, .. }: ClientIp,
    ValidatedPath(id): ValidatedPath<Uuid>,
    ValidatedJson(input): ValidatedJson<AdminPasswordResetRequest>,
) -> Result<Json<AdminAccountDto>, AppError> {
    actor.require(Permission::AdminAccountsWrite)?;
    let input = ResetPassword {
        password: SecretString::from(input.password),
        reason: &input.reason,
        ip,
    };
    let row = service.reset_password_with(&actor, id, input).await?;
    Ok(Json(row.into()))
}

/// End every session of an Account, with a reason.
#[utoipa::path(
    post, path = "/accounts/{id}/sessions/revoke", tag = TAG, operation_id = "admin_revoke_account_sessions",
    security(("bearer" = [])),
    extensions(("x-permission" = json!("admin_accounts:write"))),
    params(("id" = Uuid, Path, description = "Account id")),
    request_body = AdminReasonRequest,
    responses(
        (status = 200, body = AdminAccountDto),
        (status = 400, body = ErrorBody, description = "Malformed id"),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody, description = "Missing `admin_accounts:write`, or `password_change_required`"),
        (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody, description = "`own_account`"),
        (status = 422, body = ErrorBody),
    ),
)]
pub(in crate::modules::admin::accounts) async fn revoke_account_sessions(
    actor: Actor,
    State(service): State<AdminAccountsService>,
    ValidatedPath(id): ValidatedPath<Uuid>,
    ValidatedJson(input): ValidatedJson<AdminReasonRequest>,
) -> Result<Json<AdminAccountDto>, AppError> {
    actor.require(Permission::AdminAccountsWrite)?;
    let row = service
        .revoke_account_sessions(&actor, id, &input.reason)
        .await?;
    Ok(Json(row.into()))
}

/// Remove the MFA of another Account and end its sessions. The next sign-in enrolls again.
#[utoipa::path(
    post, path = "/accounts/{id}/mfa-reset", tag = TAG, operation_id = "admin_reset_account_mfa",
    security(("bearer" = [])),
    extensions(("x-permission" = json!("admin_accounts:write"))),
    params(("id" = Uuid, Path, description = "Account id")),
    request_body = AdminReasonRequest,
    responses(
        (status = 200, body = AdminAccountDto),
        (status = 400, body = ErrorBody, description = "Malformed id"),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody, description = "Missing `admin_accounts:write`, `permission_not_held`, or `password_change_required`"),
        (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody, description = "`own_account`, or `invalid_state` when the Account has no MFA"),
        (status = 422, body = ErrorBody),
    ),
)]
pub(in crate::modules::admin::accounts) async fn reset_account_mfa(
    actor: Actor,
    State(service): State<AdminAccountsService>,
    ValidatedPath(id): ValidatedPath<Uuid>,
    ValidatedJson(input): ValidatedJson<AdminReasonRequest>,
) -> Result<Json<AdminAccountDto>, AppError> {
    actor.require(Permission::AdminAccountsWrite)?;
    let row = service.reset_account_mfa(&actor, id, &input.reason).await?;
    Ok(Json(row.into()))
}
