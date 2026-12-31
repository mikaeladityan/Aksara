//! Request and response bodies (H02, H04).

mod invitations;
mod members;

pub(super) use invitations::{
    InvitationRequest, MyInvitationDetailDto, MyInvitationDto, MyInvitationList,
    TenantInvitationDto, TenantInvitationListQuery,
};
pub(super) use members::{
    TenantMemberDto, TenantMemberListQuery, TenantMemberRolesRequest, TenantReasonRequest,
};

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;
use validator::{Validate, ValidationError};

use super::{regions, roles::PortalRole};
use crate::permission::Permission;

const NAME_MIN: usize = 3;
const NAME_MAX: usize = 100;
const REASON_MIN: usize = 5;
const REASON_MAX: usize = 500;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub(super) enum TenantKind {
    School,
    Campus,
    Course,
    Company,
    Committee,
    Other,
}

impl TenantKind {
    pub const fn code(self) -> &'static str {
        match self {
            Self::School => "school",
            Self::Campus => "campus",
            Self::Course => "course",
            Self::Company => "company",
            Self::Committee => "committee",
            Self::Other => "other",
        }
    }

    /// The table CHECK allows only these, so an unknown text reads as `Other`.
    pub fn from_code(code: &str) -> Self {
        [
            Self::School,
            Self::Campus,
            Self::Course,
            Self::Company,
            Self::Committee,
        ]
        .into_iter()
        .find(|kind| kind.code() == code)
        .unwrap_or(Self::Other)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub(super) enum TenantStatus {
    Open,
    Closed,
}

fn error(code: &'static str, message: &'static str) -> ValidationError {
    ValidationError::new(code).with_message(message.into())
}

/// PostgreSQL refuses NUL in text and `jsonb`; a name and a reason hold no control character (H02).
/// `allowed` names the exceptions.
fn validate_no_control(text: &str, allowed: &[char]) -> Result<(), ValidationError> {
    if text
        .chars()
        .any(|c| c.is_control() && !allowed.contains(&c))
    {
        Err(control_error())
    } else {
        Ok(())
    }
}

fn control_error() -> ValidationError {
    error("control", "Teks tidak boleh memuat karakter kontrol.")
}

/// A mark that changes the reading order. `char::is_control` does not include it.
fn is_direction_mark(c: char) -> bool {
    matches!(c, '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
}

/// 3 to 100 characters without the spaces around (BR1).
fn validate_name(name: &str) -> Result<(), ValidationError> {
    validate_no_control(name, &[])?;
    if name.chars().any(is_direction_mark) {
        return Err(control_error());
    }
    if (NAME_MIN..=NAME_MAX).contains(&name.trim().chars().count()) {
        Ok(())
    } else {
        Err(error("length", "Nama harus 3 sampai 100 karakter."))
    }
}

/// 5 to 500 characters without the spaces around (BR25). It comes from a text area, so it may
/// hold line breaks and a tab. The audit row keeps it, so it holds no email address (BR23, S28).
fn validate_reason(reason: &str) -> Result<(), ValidationError> {
    validate_no_control(reason, &['\n', '\r', '\t'])?;
    if reason.contains('@') {
        return Err(error(
            "email",
            "Alasan tidak boleh memuat alamat email atau tanda @.",
        ));
    }
    if (REASON_MIN..=REASON_MAX).contains(&reason.trim().chars().count()) {
        Ok(())
    } else {
        Err(error("length", "Alasan harus 5 sampai 500 karakter."))
    }
}

fn validate_city(code: &str) -> Result<(), ValidationError> {
    match regions::name_of(code) {
        Some(_) => Ok(()),
        None => Err(error("unknown_city", "Pilih kota dari daftar.")),
    }
}

#[derive(Debug, Serialize, Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct CreateTenantRequest {
    #[validate(custom(function = "validate_name"))]
    pub name: String,
    pub kind: TenantKind,
    /// A code of `GET /portal/regions/options`.
    #[validate(
        length(max = 5, message = "Pilih kota dari daftar."),
        custom(function = "validate_city")
    )]
    pub city_code: String,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct UpdateTenantRequest {
    #[validate(custom(function = "validate_name"))]
    pub name: String,
    pub kind: TenantKind,
    /// The stored code stays valid, even when a later decree removes it.
    #[validate(length(max = 5))]
    pub city_code: String,
    /// The `version` that the person read (BR24).
    pub version: i32,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct SwitchTenantRequest {
    pub tenant_id: Uuid,
}

/// The typed name and the reason of a close (BR20, BR25).
#[derive(Debug, Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct TenantCloseRequest {
    /// The name of the Lembaga, typed by the person.
    #[validate(length(max = 200))]
    pub name: String,
    /// 5 to 500 characters. Stored in the audit row.
    #[validate(custom(function = "validate_reason"))]
    pub reason: String,
}

#[derive(Debug, Deserialize, Validate, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(deny_unknown_fields)]
pub(super) struct RegionQuery {
    /// Part of the name. Empty gives the first regions.
    #[validate(length(max = 100))]
    pub q: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub(super) struct RegionOptionDto {
    pub id: String,
    pub label: String,
    /// The province.
    pub hint: String,
}

/// At most 20 regions, sorted by name. There is no next page.
#[derive(Debug, Serialize, ToSchema)]
pub(super) struct RegionOptionList {
    pub items: Vec<RegionOptionDto>,
}

/// The profile of the active Lembaga and the own roles.
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub(super) struct TenantDto {
    pub id: Uuid,
    pub name: String,
    pub kind: TenantKind,
    pub city_code: String,
    /// The name of the city.
    pub city: String,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    pub version: i32,
    pub status: TenantStatus,
    pub roles: Vec<PortalRole>,
}

/// One Lembaga of the caller.
#[derive(Debug, Serialize, ToSchema)]
pub(super) struct MyTenantDto {
    pub id: Uuid,
    pub name: String,
    pub kind: TenantKind,
    pub city_code: String,
    pub city: String,
    pub roles: Vec<PortalRole>,
    pub status: TenantStatus,
    /// Set for a closed Lembaga only (BR21).
    #[serde(with = "time::serde::rfc3339::option")]
    pub delete_after: Option<OffsetDateTime>,
}

/// The active Lembaga of the session, with the own keys.
#[derive(Debug, Serialize, ToSchema)]
pub(super) struct ActiveTenantDto {
    pub id: Uuid,
    pub roles: Vec<PortalRole>,
    pub permissions: Vec<Permission>,
}

#[derive(Debug, Serialize, ToSchema)]
pub(super) struct MyTenantList {
    /// At most 100, sorted by name. A closed one shows to its Pemilik only.
    pub items: Vec<MyTenantDto>,
    /// `null` without an active Lembaga, or when the session names one that the caller cannot open.
    pub active: Option<ActiveTenantDto>,
}
