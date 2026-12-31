use axum::http::StatusCode;
use platform::{db, error::AppError, pagination::PageError};

#[derive(Debug, thiserror::Error)]
pub(super) enum TenantError {
    /// No membership, or the Lembaga is closed. One answer for both (BR22).
    #[error("you are not a member of this Lembaga")]
    NotAMember,
    #[error("no Lembaga is active")]
    NoActiveTenant,
    /// The page shows another Lembaga than the session (AB12).
    #[error("the active Lembaga changed")]
    TenantChanged,
    #[error("the x-expected-tenant header is missing or not a UUID")]
    ExpectedTenant,
    /// BR2.
    #[error("an account is Pemilik of at most 3 Lembaga")]
    OwnerLimit,
    /// The right was lost while the request waited.
    #[error("permission denied")]
    Forbidden,
    #[error("stale version")]
    StaleVersion,
    #[error("member not found")]
    MemberNotFound,
    /// BR6.
    #[error("a Lembaga needs one Pemilik")]
    LastOwner,
    /// S14.
    #[error("this action does not apply to the own membership")]
    OwnMembership,
    #[error("invitation not found")]
    InvitationNotFound,
    /// BR12.
    #[error("this invitation is not valid any more")]
    InvitationEnded,
    #[error("this email is a member already")]
    AlreadyMember,
    #[error("this email has an open invitation")]
    AlreadyInvited,
    /// BR8.
    #[error("the daily limit of invitations is reached")]
    InvitationLimit { retry_after_secs: u64 },
    /// The limit per client address (S15).
    #[error(transparent)]
    Limit(#[from] AppError),
    /// The typed name of a close differs from the stored one (BR20).
    #[error("the typed name does not match the name of the Lembaga")]
    NameMismatch,
    #[error("this Lembaga cannot be reopened")]
    InvalidState,
    #[error("unknown city")]
    UnknownCity,
    #[error("idempotency key reused")]
    KeyReused,
    #[error("idempotency key in progress")]
    KeyInProgress,
    #[error(transparent)]
    Db(#[from] sqlx::Error),
    #[error(transparent)]
    Page(#[from] PageError),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
}

fn coded(status: StatusCode, code: &'static str, err: &TenantError) -> AppError {
    AppError::Coded {
        status,
        code,
        message: err.to_string(),
        details: None,
    }
}

impl From<TenantError> for AppError {
    fn from(err: TenantError) -> Self {
        match err {
            TenantError::NotAMember => coded(StatusCode::NOT_FOUND, "not_a_member", &err),
            TenantError::NoActiveTenant => coded(StatusCode::CONFLICT, "no_active_tenant", &err),
            TenantError::TenantChanged => coded(StatusCode::CONFLICT, "tenant_changed", &err),
            TenantError::OwnerLimit => coded(StatusCode::CONFLICT, "owner_limit", &err),
            TenantError::MemberNotFound => AppError::NotFound(err.to_string()),
            TenantError::LastOwner => coded(StatusCode::CONFLICT, "last_owner", &err),
            TenantError::OwnMembership => coded(StatusCode::CONFLICT, "own_membership", &err),
            TenantError::InvitationNotFound => AppError::NotFound(err.to_string()),
            TenantError::InvitationEnded => coded(StatusCode::CONFLICT, "invitation_ended", &err),
            TenantError::AlreadyMember => coded(StatusCode::CONFLICT, "already_member", &err),
            TenantError::AlreadyInvited => coded(StatusCode::CONFLICT, "already_invited", &err),
            TenantError::InvitationLimit { .. } => {
                coded(StatusCode::TOO_MANY_REQUESTS, "invitation_limit", &err)
            }
            TenantError::NameMismatch => {
                coded(StatusCode::UNPROCESSABLE_ENTITY, "name_mismatch", &err)
            }
            TenantError::InvalidState => AppError::InvalidState(err.to_string()),
            TenantError::Limit(inner) => inner,
            TenantError::ExpectedTenant => AppError::BadRequest(err.to_string()),
            TenantError::Forbidden => AppError::Forbidden,
            TenantError::StaleVersion => AppError::StaleVersion,
            TenantError::UnknownCity => {
                let mut errors = validator::ValidationErrors::new();
                errors.add(
                    "city_code",
                    validator::ValidationError::new("unknown_city")
                        .with_message("Pilih kota dari daftar.".into()),
                );
                AppError::Validation(errors)
            }
            TenantError::KeyReused => AppError::IdempotencyKeyReused,
            TenantError::KeyInProgress => AppError::IdempotencyInProgress,
            TenantError::Db(inner) => db::app_error(inner),
            TenantError::Page(inner) => AppError::from(inner),
            TenantError::Json(inner) => AppError::Internal(inner.into()),
        }
    }
}
