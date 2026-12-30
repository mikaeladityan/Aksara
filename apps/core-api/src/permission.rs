//! The permission registry of this app and the caller type that carries it.

use platform::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// The authenticated caller of this app.
pub type Actor = platform::auth::Actor<Permission>;

/// One permission key, `<module>:<action>`. The registry lives in code: a key in the database that
/// is not here is ignored on load and refused on write (S20).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
pub enum Permission {
    /// Search and read Accounts.
    #[serde(rename = "admin_accounts:read")]
    AdminAccountsRead,
    /// Create, edit, move, suspend, unlock, and reset Accounts.
    #[serde(rename = "admin_accounts:write")]
    AdminAccountsWrite,
    /// Read Divisions, Positions, Roles, and key sets.
    #[serde(rename = "admin_org:read")]
    AdminOrgRead,
    /// Change Divisions, Positions, Roles, and key sets.
    #[serde(rename = "admin_org:write")]
    AdminOrgWrite,
}

impl Permission {
    /// The keys of the Internal Admin identity, in registry order. A Role holds only these.
    /// Add a new variant here too; the registry test checks the keys.
    pub const ADMIN: &[Self] = &[
        Self::AdminAccountsRead,
        Self::AdminAccountsWrite,
        Self::AdminOrgRead,
        Self::AdminOrgWrite,
    ];

    pub const fn key(self) -> &'static str {
        match self {
            Self::AdminAccountsRead => "admin_accounts:read",
            Self::AdminAccountsWrite => "admin_accounts:write",
            Self::AdminOrgRead => "admin_org:read",
            Self::AdminOrgWrite => "admin_org:write",
        }
    }

    /// The key that a Role must also hold for this one to be usable.
    pub const fn prerequisite(self) -> Option<Self> {
        match self {
            Self::AdminAccountsWrite => Some(Self::AdminAccountsRead),
            Self::AdminOrgWrite => Some(Self::AdminOrgRead),
            Self::AdminAccountsRead | Self::AdminOrgRead => None,
        }
    }

    /// The choices of other modules that the task of this key needs (S27, ADR 0017). No wildcard arm: a new
    /// key must answer. A read key lists the reference of a list filter.
    pub const fn references(self) -> &'static [Reference] {
        match self {
            Self::AdminAccountsRead | Self::AdminAccountsWrite => &[Reference::Role],
            Self::AdminOrgRead | Self::AdminOrgWrite => &[],
        }
    }

    /// An unknown key is `None`, so a stored key of a removed permission still loads.
    pub fn admin_from_key(key: &str) -> Option<Self> {
        Self::ADMIN.iter().copied().find(|p| p.key() == key)
    }
}

/// A choice that a form of another module needs. Its options endpoint answers id, label, and hint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Reference {
    Role,
}

impl Reference {
    pub const ALL: &[Self] = &[Self::Role];

    /// The read key of the module that owns the data. Its holder may use the choice too.
    pub const fn owner(self) -> Permission {
        match self {
            Self::Role => Permission::AdminOrgRead,
        }
    }

    /// True when one of `keys` opens this choice.
    fn is_open_with(self, holds: impl Fn(Permission) -> bool) -> bool {
        holds(self.owner())
            || Permission::ADMIN
                .iter()
                .any(|key| key.references().contains(&self) && holds(*key))
    }
}

/// The gate of an options endpoint: 403 unless a key of the actor opens the choice.
pub fn require_reference(actor: &Actor, reference: Reference) -> Result<(), AppError> {
    if reference.is_open_with(|key| actor.has(key)) {
        Ok(())
    } else {
        Err(AppError::Forbidden)
    }
}

/// The choices that these keys open, for `GET /admin/me`.
pub fn open_references(keys: &[Permission]) -> Vec<Reference> {
    Reference::ALL
        .iter()
        .copied()
        .filter(|reference| reference.is_open_with(|key| keys.contains(&key)))
        .collect()
}

#[cfg(test)]
mod tests {
    use platform::error::AppError;
    use uuid::Uuid;

    use super::{Actor, Permission, Reference, open_references, require_reference};

    #[test]
    fn a_key_of_the_task_or_of_the_owner_opens_a_reference() {
        for (keys, open) in [
            (vec![], false),
            (vec![Permission::AdminOrgWrite], false),
            (vec![Permission::AdminOrgRead], true),
            (vec![Permission::AdminAccountsRead], true),
            (vec![Permission::AdminAccountsWrite], true),
        ] {
            let actor = Actor::new(Uuid::now_v7(), keys.iter().copied(), false);
            for reference in Reference::ALL {
                let gate = require_reference(&actor, *reference);
                if open {
                    assert!(gate.is_ok(), "{keys:?}");
                } else {
                    assert!(matches!(gate, Err(AppError::Forbidden)), "{keys:?}");
                }
            }
            assert_eq!(open_references(&keys).is_empty(), !open, "{keys:?}");
        }
    }

    #[test]
    fn a_key_matches_its_serialized_name_and_resolves_back() {
        for permission in Permission::ADMIN {
            let json = serde_json::to_value(permission).unwrap();

            assert_eq!(json, permission.key());
            assert_eq!(
                Permission::admin_from_key(permission.key()),
                Some(*permission)
            );
        }
        assert_eq!(Permission::admin_from_key("portal_exams:read"), None);
    }

    #[test]
    fn a_write_key_needs_its_read_key() {
        assert_eq!(
            Permission::AdminAccountsWrite.prerequisite(),
            Some(Permission::AdminAccountsRead)
        );
        assert_eq!(
            Permission::AdminOrgWrite.prerequisite(),
            Some(Permission::AdminOrgRead)
        );
        assert_eq!(Permission::AdminOrgRead.prerequisite(), None);
        assert_eq!(Permission::AdminAccountsRead.prerequisite(), None);
    }
}
