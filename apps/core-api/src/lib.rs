//! The core API of Aksara: the backend of the Admin and Portal domains. The library serves the HTTP
//! binary, the OpenAPI dump, the worker, and the integration tests.

pub mod config;
pub mod migrations;
pub mod permission;

mod app;
mod jobs;
mod modules;
mod schedules;
mod state;

pub use app::{STOP_LIMIT, app, router};
pub use jobs::run as run_worker;
pub use modules::admin::auth::{
    CreateAdminError, CreateAdminInput, CreatedAdmin, SeededAdmin, UatSeedError, create_admin,
    seed_uat_admin,
};
pub use state::AppState;
