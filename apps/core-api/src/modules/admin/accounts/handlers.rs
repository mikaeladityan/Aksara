//! HTTP adapter of admin accounts: every handler checks its key first (S01), reads the request,
//! calls the service, and maps the row to its DTO (A04). The `#[utoipa::path]` blocks are the
//! contract (H06).

pub(super) mod accounts;
pub(super) mod divisions;
pub(super) mod options;
pub(super) mod organization;
pub(super) mod positions;
pub(super) mod roles;

const TAG: &str = "admin-accounts";
