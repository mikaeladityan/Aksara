//! The gate of a tenant route: steps 1 to 4 of docs/modules/lembaga/flow.md. Each request reads the
//! membership and the roles again (BR16).

use axum::{
    extract::{FromRef, FromRequestParts},
    http::request::Parts,
};
use uuid::Uuid;

use super::{
    error::TenantError,
    service::{Member, PortalTenantsService},
};
use crate::modules::portal::auth::PortalSession;
use platform::error::AppError;

const EXPECTED_TENANT: &str = "x-expected-tenant";

impl<S> FromRequestParts<S> for Member
where
    S: Send + Sync,
    PortalTenantsService: FromRef<S>,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let session = PortalSession::from_request_parts(parts, state).await?;
        let active = session
            .active_tenant_id()
            .ok_or(TenantError::NoActiveTenant)?;
        // The header can only refuse. It never chooses a Lembaga (AB2).
        let expected: Uuid = parts
            .headers
            .get(EXPECTED_TENANT)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| Uuid::parse_str(value).ok())
            .ok_or(TenantError::ExpectedTenant)?;
        if expected != active {
            return Err(TenantError::TenantChanged.into());
        }
        let service = PortalTenantsService::from_ref(state);
        Ok(service.member(active, session.account_id()).await?)
    }
}
