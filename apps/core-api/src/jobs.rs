//! Worker process wiring. Each module registers its workers; schedules run only where enabled (J09).

use std::sync::Arc;

use apalis::prelude::Monitor;
use platform::{
    outbox::{Dispatch, DispatchError},
    shutdown,
    worker::{SHUTDOWN_TIMEOUT, supervised_run},
};
use uuid::Uuid;

use crate::{schedules, state::AppState};

/// The one relay dispatcher of the app: a `match` on the queue constants of each module. Every push
/// uses the outbox id as the idempotency key (J03).
struct AppDispatch;

impl Dispatch for AppDispatch {
    async fn push(
        &self,
        queue: &str,
        _key: Uuid,
        _payload: serde_json::Value,
    ) -> Result<(), DispatchError> {
        Err(DispatchError::UnknownQueue(queue.to_owned()))
    }
}

pub async fn run(state: AppState) -> anyhow::Result<()> {
    let mut monitor = Monitor::new().shutdown_timeout(SHUTDOWN_TIMEOUT);

    if state.config.worker_run_schedules {
        monitor = schedules::register(monitor, &state, Arc::new(AppDispatch))?;
    }

    supervised_run(monitor, shutdown::signal()).await
}

#[cfg(test)]
mod tests {
    use platform::outbox::{Dispatch, DispatchError};
    use uuid::Uuid;

    use super::AppDispatch;

    /// An unmapped queue name is an error the relay records, never a silent drop.
    #[tokio::test]
    async fn the_relay_dispatcher_refuses_an_unknown_queue() {
        let result = AppDispatch
            .push("nope", Uuid::now_v7(), serde_json::json!({}))
            .await;

        assert!(matches!(result, Err(DispatchError::UnknownQueue(_))));
    }
}
