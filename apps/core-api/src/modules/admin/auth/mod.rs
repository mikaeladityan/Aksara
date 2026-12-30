//! Admin auth: Internal Admin login, revocable sessions, and the permission read path.
//! Owns tables: admin_divisions, admin_positions, admin_roles, admin_role_permissions, admin_accounts,
//! admin_sessions, admin_mfa_credentials, admin_mfa_recovery_codes. Depends on: no other module.
//! Design: docs/modules/admin-auth/.

mod authenticate;
mod bootstrap;
mod dto;
mod error;
mod handlers;
mod mfa;
#[cfg(test)]
mod mfa_tests;
mod model;
mod repository;
mod routes;
mod service;
#[cfg(test)]
pub(crate) mod test_support;
#[cfg(test)]
mod tests;
mod uat_seed;

pub(crate) use authenticate::authenticate_admin;
pub use bootstrap::{CreateAdminError, CreateAdminInput, CreatedAdmin, create_admin};
/// The Role reference of an Account DTO, for admin-accounts.
pub(crate) use dto::AdminRoleRef;
/// The status enum of `admin_accounts`, for admin-accounts (A02).
pub(crate) use model::AccountStatus;
pub(crate) use routes::router;
pub(crate) use service::{AdminAuthService, IDLE_SECS};
pub use uat_seed::{SeededAdmin, UatSeedError, seed_uat_admin};
