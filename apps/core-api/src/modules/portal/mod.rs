//! Portal features (ADR 0006). One folder per feature below this one. Portal code never reaches
//! into `admin/` (ADR 0005).

pub(crate) mod auth;
pub(crate) mod tenants;
