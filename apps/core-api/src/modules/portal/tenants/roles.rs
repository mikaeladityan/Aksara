//! The five roles of a Lembaga and the keys of each (ADR 0015). The API checks the key, never the role.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::permission::Permission;

/// A Portal role. It has nothing to do with an Internal Admin `Role`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub(super) enum PortalRole {
    Owner,
    Admin,
    Operator,
    Teacher,
    Proctor,
}

impl PortalRole {
    /// The stored text of the role.
    pub const fn code(self) -> &'static str {
        match self {
            Self::Owner => "owner",
            Self::Admin => "admin",
            Self::Operator => "operator",
            Self::Teacher => "teacher",
            Self::Proctor => "proctor",
        }
    }

    /// An unknown text is `None`; the table CHECK allows only the five.
    pub fn from_code(code: &str) -> Option<Self> {
        [
            Self::Owner,
            Self::Admin,
            Self::Operator,
            Self::Teacher,
            Self::Proctor,
        ]
        .into_iter()
        .find(|role| role.code() == code)
    }

    const fn permissions(self) -> &'static [Permission] {
        match self {
            Self::Owner => Permission::PORTAL,
            Self::Admin => &[
                Permission::TenantsWrite,
                Permission::MembersRead,
                Permission::MembersWrite,
            ],
            Self::Operator | Self::Teacher | Self::Proctor => &[],
        }
    }
}

pub(super) fn roles_of(codes: &[String]) -> Vec<PortalRole> {
    codes
        .iter()
        .filter_map(|code| PortalRole::from_code(code))
        .collect()
}

/// The keys of all roles together, in registry order, each once.
pub(super) fn permissions_of(roles: &[PortalRole]) -> Vec<Permission> {
    Permission::PORTAL
        .iter()
        .copied()
        .filter(|key| roles.iter().any(|role| role.permissions().contains(key)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{PortalRole, permissions_of, roles_of};
    use crate::permission::Permission as P;

    #[test]
    fn each_role_gets_the_keys_of_the_matrix() {
        // README → Actors and permissions, BR5.
        let admin = [P::TenantsWrite, P::MembersRead, P::MembersWrite];
        for (role, keys) in [
            (PortalRole::Owner, P::PORTAL.to_vec()),
            (PortalRole::Admin, admin.to_vec()),
            (PortalRole::Operator, vec![]),
            (PortalRole::Teacher, vec![]),
            (PortalRole::Proctor, vec![]),
        ] {
            assert_eq!(permissions_of(&[role]), keys, "{role:?}");
        }
        assert_eq!(
            permissions_of(&[PortalRole::Teacher, PortalRole::Admin, PortalRole::Admin]),
            admin
        );
    }

    #[test]
    fn a_stored_text_resolves_back_to_its_role() {
        let codes = ["owner", "admin", "operator", "teacher", "proctor", "boss"].map(str::to_owned);

        let roles = roles_of(&codes);

        assert_eq!(roles.len(), 5);
        assert!(
            roles
                .iter()
                .map(|role| role.code())
                .eq(codes.iter().take(5))
        );
    }
}
