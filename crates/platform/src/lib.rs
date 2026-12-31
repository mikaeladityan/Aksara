//! The shared backend platform: errors, audit, authentication plumbing, database, queues, and rate
//! limits. It imports no app and no business module. An app brings its permission enum, its
//! config, its state, and its list of schedules.

pub mod access_log; // S03, operations.md
pub mod audit;
pub mod auth;
pub mod client_ip; // S04
pub mod config;
pub mod db;
pub mod error;
mod extract;
pub mod headers;
pub mod idempotency; // S11
pub mod iso_date;
pub mod jobs; // backend-jobs → setup.md
pub mod mail; // ADR 0021, J03
pub mod oidc; // ADR 0021
pub mod options; // S27
pub mod outbox; // backend-jobs → outbox.md
pub mod pagination;
pub mod rate_limit; // S15
pub mod redact; // S03
pub mod request_id;
pub mod retention; // backend-database → soft-delete.md
pub mod schedules; // backend-jobs → schedules.md
pub mod search; // S22, D04
pub mod serve; // C06
pub mod shutdown;
#[cfg(any(test, feature = "test-support"))]
pub mod test_support;
pub mod trim;
pub mod worker;

pub use extract::{IdempotencyKey, ValidatedJson, ValidatedPath, ValidatedQuery};
