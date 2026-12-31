//! Worker process wiring. Each module registers its workers; schedules run only where enabled (J09).

use std::sync::Arc;

use apalis::prelude::Monitor;
use platform::{
    outbox::{Dispatch, DispatchError},
    shutdown,
    worker::{SHUTDOWN_TIMEOUT, supervised_run},
};
use uuid::Uuid;

use crate::{
    modules::portal::auth::{MailQueues, register_mail_workers},
    schedules,
    state::AppState,
};

/// The one relay dispatcher of the app: a `match` on the queue constants of each module. Every push
/// uses the outbox id as the idempotency key (J03).
struct AppDispatch {
    portal_mail: MailQueues,
}

impl Dispatch for AppDispatch {
    async fn push(
        &self,
        queue: &str,
        key: Uuid,
        payload: serde_json::Value,
    ) -> Result<(), DispatchError> {
        // One module has queues. A second one adds its own arm by queue prefix.
        self.portal_mail.push(queue, key, payload).await
    }
}

pub async fn run(state: AppState) -> anyhow::Result<()> {
    let mail = MailQueues::new(&state.redis);
    let monitor = Monitor::new().shutdown_timeout(SHUTDOWN_TIMEOUT);
    let mut monitor = register_mail_workers(monitor, &mail, &state.portal_mail);

    if state.config.worker_run_schedules {
        let dispatch = Arc::new(AppDispatch { portal_mail: mail });
        monitor = schedules::register(monitor, &state, dispatch)?;
    }

    supervised_run(monitor, shutdown::signal()).await
}

#[cfg(test)]
mod tests {
    use platform::outbox::{Dispatch, DispatchError};
    use secrecy::ExposeSecret;
    use uuid::Uuid;

    use super::AppDispatch;
    use crate::{config::Config, modules::portal::auth::MailQueues};

    async fn dispatcher() -> AppDispatch {
        let url = Config::for_tests().redis_url;
        let client = redis::Client::open(url.expose_secret()).unwrap();
        let redis = client.get_connection_manager().await.unwrap();
        AppDispatch {
            portal_mail: MailQueues::new(&redis),
        }
    }

    /// An unmapped queue name is an error the relay records, never a silent drop.
    #[tokio::test]
    async fn the_relay_dispatcher_refuses_an_unknown_queue() {
        let result = dispatcher()
            .await
            .push("nope", Uuid::now_v7(), serde_json::json!({}))
            .await;

        assert!(matches!(result, Err(DispatchError::UnknownQueue(_))));
    }

    #[tokio::test]
    async fn the_relay_dispatcher_pushes_each_mail_queue_and_checks_the_payload() {
        let dispatcher = dispatcher().await;
        let id = Uuid::now_v7();
        for (queue, field) in [
            ("portal_auth.confirmation_mail", "registration_id"),
            ("portal_auth.account_exists_mail", "account_id"),
            ("portal_auth.reset_mail", "reset_id"),
            ("portal_auth.password_changed_mail", "account_id"),
        ] {
            let payload = serde_json::json!({ field: id, "mail_id": id });
            let pushed = dispatcher.push(queue, Uuid::now_v7(), payload).await;
            let wrong = dispatcher
                .push(queue, Uuid::now_v7(), serde_json::json!({}))
                .await;

            assert!(pushed.is_ok(), "{queue}: {pushed:?}");
            assert!(matches!(wrong, Err(DispatchError::Payload(_))), "{queue}");
        }
    }
}
