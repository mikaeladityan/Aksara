//! HTTP integration tests. One test binary for all files: each binary under `tests/` links every
//! dependency again. Add a feature as one `mod` line here (backend-testing).

// clippy's allow-in-tests settings cover #[test] fns only, not the helpers of this binary.
#![allow(
    clippy::indexing_slicing,
    reason = "a test reads JSON by key; a missing key fails the test"
)]

mod admin_accounts;
mod admin_auth;
mod admin_grants;
mod admin_guard_races;
mod admin_mfa;
mod admin_org_divisions;
mod admin_org_positions;
mod admin_org_races;
mod admin_org_roles;
mod admin_org_schema;
mod admin_org_tree;
mod admin_org_version_checks;
mod admin_session;
mod common;
mod health;
mod idempotency;
mod middleware;
mod migrations;
mod openapi_contract;
mod platform_grants;
mod portal_google;
mod portal_links;
mod portal_schema;
mod portal_secrets;
mod portal_session;
mod schema_security;
mod tenant_close;
mod tenant_invitations;
mod tenant_members;
mod tenant_profile;
mod tenant_schema;
