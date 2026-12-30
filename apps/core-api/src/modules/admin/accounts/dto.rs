//! Request and response DTOs of docs/modules/admin-accounts/api.md. Names carry the `Admin`
//! prefix: schema names are global in `openapi.json`.

mod accounts;
mod divisions;
mod organization;
mod positions;
mod registry;
mod roles;

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;
use validator::Validate;

use platform::pagination::{AdminSortDir, Sort, SortDir};

pub use accounts::{
    AdminAccountDto, AdminAccountList, AdminAccountListQuery, AdminAccountSort,
    AdminCreateAccountRequest, AdminMoveAccountRequest, AdminPasswordResetRequest,
    AdminUpdateAccountRequest,
};
pub use divisions::{AdminCreateDivisionRequest, AdminDivisionDto, AdminUpdateDivisionRequest};
pub use organization::AdminOrganization;
pub use positions::{
    AdminCreatePositionRequest, AdminPositionDto, AdminPositionList, AdminPositionOrderRequest,
    AdminUpdatePositionRequest,
};
pub use registry::AdminPermissionRegistry;
pub use roles::{
    AdminCreateRoleRequest, AdminDivisionState, AdminRoleDetailDto, AdminRolePosition,
    AdminSetPermissionsRequest,
};

/// Id and name of a Division or a Position.
#[derive(Debug, Serialize, ToSchema)]
pub struct AdminOrgRef {
    pub id: Uuid,
    pub name: String,
}

/// Body of an action that changes a state and needs a reason (BR7, S14).
#[derive(Debug, Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct AdminReasonRequest {
    /// 3 to 500 characters. Stored in the audit entry.
    #[validate(length(min = 3, max = 500))]
    pub reason: String,
}

/// Reads a `version`. A missing, non-integer, or out-of-range value becomes 0, so the `range`
/// check answers 422 on `version` and no serde error answers 400 (BR18, AC18).
fn version_or_invalid<'de, D>(deserializer: D) -> Result<i32, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(value
        .as_i64()
        .and_then(|number| i32::try_from(number).ok())
        .unwrap_or(0))
}

/// The sort of a list query: the default is `name` ascending (api.md → List query).
pub(super) fn sort_of<D, K: From<D>>(
    key: Option<D>,
    dir: Option<AdminSortDir>,
    default_key: K,
) -> Sort<K> {
    Sort {
        key: key.map_or(default_key, K::from),
        dir: dir.map_or(SortDir::Asc, SortDir::from),
    }
}

#[cfg(test)]
mod tests {
    use validator::Validate;

    use uuid::Uuid;

    use super::{AdminAccountListQuery, AdminCreateAccountRequest, AdminPasswordResetRequest};

    /// ADR 0010 AB19 (S03): the operator password never prints in a `{:?}`.
    #[test]
    fn debug_hides_the_operator_password() {
        let create = AdminCreateAccountRequest {
            name: "Ops".to_owned(),
            email: "ops@example.com".to_owned(),
            password: "pw-first-secret-long".to_owned(),
            role_id: Uuid::nil(),
        };
        let reset = AdminPasswordResetRequest {
            password: "pw-reset-secret-long".to_owned(),
            reason: "lost".to_owned(),
        };

        let printed = format!("{create:?} {reset:?}");

        assert!(!printed.contains("secret"), "{printed}");
        assert_eq!(
            printed,
            "AdminCreateAccountRequest { *** } AdminPasswordResetRequest { *** }"
        );
    }

    /// The BR12a rule runs on every list `q` (the case table lives in `shared::search`), with
    /// the length rule of the field.
    const CASES: [(&str, bool); 4] = [("ab", false), ("!!!", false), ("abc", true), ("%abc", true)];

    fn accounts(q: &str) -> bool {
        let query = AdminAccountListQuery {
            q: Some(q.to_owned()),
            status: None,
            role_id: None,
            sort: None,
            dir: None,
            cursor: None,
            limit: None,
        };
        query.validate().is_ok()
    }

    #[test]
    fn search_text_follows_br12a() {
        let long = "a".repeat(101);
        for (q, ok) in CASES.iter().copied().chain([(long.as_str(), false)]) {
            assert_eq!(accounts(q), ok, "accounts {q:?}");
        }
    }
}
