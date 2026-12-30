//! The permission registry that the key editor reads.

use serde::Serialize;
use utoipa::ToSchema;

use crate::{modules::admin::accounts::service::permission_registry, permission::Permission};

/// The keys of one module prefix.
#[derive(Debug, Serialize, ToSchema)]
pub struct AdminPermissionGroup {
    /// Prefix before `:`.
    pub module: String,
    pub keys: Vec<Permission>,
}

/// The registry: every key, grouped by module prefix.
#[derive(Debug, Serialize, ToSchema)]
pub struct AdminPermissionRegistry {
    pub groups: Vec<AdminPermissionGroup>,
}

impl AdminPermissionRegistry {
    /// Every key of the registry, grouped by the prefix before `:` (N3).
    pub(in crate::modules::admin::accounts) fn current() -> Self {
        Self {
            groups: permission_registry()
                .into_iter()
                .map(|(module, keys)| AdminPermissionGroup { module, keys })
                .collect(),
        }
    }
}
