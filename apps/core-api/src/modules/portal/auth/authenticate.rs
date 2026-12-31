//! Session authentication for `/portal/*` (S20, S25). The token only names a session; the session
//! and the account come from Postgres on every request, so a revoke applies at once.

use axum::{
    extract::{FromRequestParts, Request, State},
    http::{header::AUTHORIZATION, request::Parts},
    middleware::Next,
    response::Response,
};
use uuid::Uuid;

use super::{
    model::SessionContext,
    service::{PortalActor, PortalAuthService},
};
use platform::error::AppError;

/// Request extension set by `authenticate_portal`. A handler that extracts it answers 401 without
/// a live session.
#[derive(Debug, Clone)]
pub(crate) struct PortalSession {
    pub(super) actor: PortalActor,
    pub(super) session_id: Uuid,
    pub(super) context: SessionContext,
}

impl PortalSession {
    pub(crate) fn account_id(&self) -> Uuid {
        self.context.account_id
    }

    pub(crate) fn session_id(&self) -> Uuid {
        self.session_id
    }

    /// The email of the account, for the own-row reads of ADR 0022. From the session, never a request.
    pub(crate) fn email(&self) -> &str {
        &self.context.email
    }

    pub(crate) fn active_tenant_id(&self) -> Option<Uuid> {
        self.context.active_tenant_id
    }
}

#[cfg(test)]
impl PortalSession {
    /// A session without its row, for a test that calls a service of another module.
    pub(crate) fn for_tests(account_id: Uuid, email: &str) -> Self {
        Self {
            actor: PortalActor::new(account_id, [], false),
            session_id: Uuid::nil(),
            context: SessionContext {
                session_id: Uuid::nil(),
                account_id,
                name: String::new(),
                email: email.to_owned(),
                has_password: true,
                google_linked: false,
                active_tenant_id: None,
                needs_touch: false,
            },
        }
    }
}

impl<S: Send + Sync> FromRequestParts<S> for PortalSession {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        parts
            .extensions
            .get::<Self>()
            .cloned()
            .ok_or(AppError::Unauthorized)
    }
}

/// Verifies the bearer token of a request under `/portal`. A request without an `Authorization`
/// header continues. A bad header, a bad token, or a dead session is 401. Other paths are not
/// touched (S20).
pub(crate) async fn authenticate_portal(
    State(service): State<PortalAuthService>,
    mut request: Request,
    next: Next,
) -> Result<Response, AppError> {
    let path = request.uri().path();
    if path != "/portal" && !path.starts_with("/portal/") {
        return Ok(next.run(request).await);
    }
    if let Some(value) = request.headers().get(AUTHORIZATION) {
        let token = value
            .to_str()
            .ok()
            .and_then(|v| v.strip_prefix("Bearer "))
            .ok_or(AppError::Unauthorized)?;
        let session = service.authenticate(token).await?;
        request.extensions_mut().insert(session);
    }
    Ok(next.run(request).await)
}
