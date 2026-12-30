use std::{collections::HashSet, hash::Hash};

use axum::{extract::FromRequestParts, http::request::Parts};
use uuid::Uuid;

use crate::error::AppError;

/// The authenticated caller, generic over the permission enum `P` of the app: this crate knows no
/// business permission. Extracting it rejects the request with 401 when no valid token was sent.
#[derive(Debug, Clone)]
pub struct Actor<P> {
    user_id: Uuid,
    is_system: bool,
    permissions: HashSet<P>,
}

impl<P: Copy + Eq + Hash> Actor<P> {
    pub fn new(user_id: Uuid, permissions: impl IntoIterator<Item = P>, is_system: bool) -> Self {
        Self {
            user_id,
            is_system,
            permissions: permissions.into_iter().collect(),
        }
    }

    /// Internal actor for jobs, migrations, and tests. Bypasses permission checks.
    pub fn system() -> Self {
        Self::new(Uuid::nil(), [], true)
    }

    pub fn user_id(&self) -> Uuid {
        self.user_id
    }

    pub fn is_system(&self) -> bool {
        self.is_system
    }

    /// True when the actor holds the permission or is a system actor. For a rule that compares
    /// the actor with what it grants (BR8); a gate uses `require`.
    pub fn has(&self, permission: P) -> bool {
        self.is_system || self.permissions.contains(&permission)
    }

    /// Returns 403 unless the actor has the permission or is a system actor.
    pub fn require(&self, permission: P) -> Result<(), AppError> {
        if self.is_system || self.permissions.contains(&permission) {
            Ok(())
        } else {
            Err(AppError::Forbidden)
        }
    }
}

impl<S, P> FromRequestParts<S> for Actor<P>
where
    S: Send + Sync,
    P: Clone + Send + Sync + 'static,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        parts
            .extensions
            .get::<Self>()
            .cloned()
            .ok_or(AppError::Unauthorized)
    }
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::Actor;
    use crate::error::AppError;

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    enum Key {
        Read,
        Write,
    }

    #[test]
    fn an_actor_passes_only_the_gates_it_holds() {
        let actor = Actor::new(Uuid::now_v7(), [Key::Read], false);

        assert!(actor.require(Key::Read).is_ok());
        assert!(matches!(
            actor.require(Key::Write),
            Err(AppError::Forbidden)
        ));
        assert!(!actor.has(Key::Write));
    }

    #[test]
    fn a_system_actor_passes_every_gate() {
        let actor = Actor::<Key>::system();

        assert!(actor.is_system());
        assert!(actor.require(Key::Write).is_ok());
    }
}
