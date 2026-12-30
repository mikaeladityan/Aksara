//! Admin accounts: Internal Admin Account management, the Role choices, and the permission keys of a
//! Role. Owns no table: it changes the tables of admin-auth through
//! its own repository. Depends on: admin-auth (`AdminAuthService`, from T6 on).
//! Design: docs/modules/admin-accounts/.

mod dto;
mod error;
mod handlers;
mod model;
mod repository;
mod routes;
mod service;

/// Query-only enums. `IntoParams` does not register them, so `ApiDoc` lists them (`app.rs`).
pub(crate) use dto::AdminAccountSort;
pub(crate) use routes::router;
pub(crate) use service::AdminAccountsService;
