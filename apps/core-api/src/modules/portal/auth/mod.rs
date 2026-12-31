//! Portal auth: sign-in of a Portal account, revocable sessions, and the own password.
//! Owns tables: portal_accounts, portal_identities, portal_registrations, portal_password_resets,
//! portal_mail_requests, mail_deliveries, portal_sessions. Depends on: no other module.
//! Design: docs/modules/portal-auth/.

mod authenticate;
mod dto;
mod error;
mod google;
mod handlers;
mod jobs;
mod mail;
mod model;
mod repository;
mod routes;
mod service;
#[cfg(test)]
mod tests;

pub(crate) use authenticate::{PortalSession, authenticate_portal};
pub(crate) use google::GoogleSignIn;
pub(crate) use jobs::{
    CONCURRENCY, JOB_TIMEOUT, MailQueues, POLL_INTERVAL, Retry, is_first, mail_worker, push_job,
    register_mail_workers, settle,
};
pub(crate) use mail::{MailJobError, PortalMailService};
pub(crate) use routes::router;
pub(crate) use service::PortalAuthService;
