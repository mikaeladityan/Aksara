//! The Lembaga: its profile, the memberships, and the choice of the active one. In code a Lembaga is a
//! Tenant. Owns tables: tenants, portal_members, portal_invitations, portal_invitation_sends.
//! Depends on: portal/auth (sessions and accounts). Design: docs/modules/lembaga/.

mod access;
mod dto;
mod error;
mod handlers;
mod jobs;
mod model;
mod regions;
mod repository;
mod roles;
mod routes;
mod service;

pub(crate) use jobs::TenantQueues;
pub(crate) use routes::router;
pub(crate) use service::PortalTenantsService;
