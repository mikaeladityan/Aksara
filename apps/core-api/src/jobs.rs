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
    modules::portal::{
        auth::{MailQueues, register_mail_workers},
        tenants::{TenantQueues, register_tenant_mail_workers},
    },
    schedules,
    state::AppState,
};

/// The one relay dispatcher of the app: a `match` on the queue constants of each module. Every push
/// uses the outbox id as the idempotency key (J03).
struct AppDispatch {
    portal_mail: MailQueues,
    portal_tenants: TenantQueues,
}

impl Dispatch for AppDispatch {
    async fn push(
        &self,
        queue: &str,
        key: Uuid,
        payload: serde_json::Value,
    ) -> Result<(), DispatchError> {
        // One arm per module, by queue prefix.
        if queue.starts_with("portal_tenants.") {
            return self.portal_tenants.push(queue, key, payload).await;
        }
        self.portal_mail.push(queue, key, payload).await
    }
}

pub async fn run(state: AppState) -> anyhow::Result<()> {
    let mail = MailQueues::new(&state.redis);
    let monitor = Monitor::new().shutdown_timeout(SHUTDOWN_TIMEOUT);
    let monitor = register_mail_workers(monitor, &mail, &state.portal_mail);
    let tenants = TenantQueues::new(&state.redis);
    let mut monitor = register_tenant_mail_workers(monitor, &tenants, &state.tenant_mail);

    if state.config.worker_run_schedules {
        let dispatch = Arc::new(AppDispatch {
            portal_mail: mail,
            portal_tenants: tenants,
        });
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
    use crate::{
        config::Config,
        modules::portal::{auth::MailQueues, tenants::TenantQueues},
    };

    async fn dispatcher() -> AppDispatch {
        let url = Config::for_tests().redis_url;
        let client = redis::Client::open(url.expose_secret()).unwrap();
        let redis = client.get_connection_manager().await.unwrap();
        AppDispatch {
            portal_mail: MailQueues::new(&redis),
            portal_tenants: TenantQueues::new(&redis),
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
    async fn the_relay_dispatcher_knows_the_invitation_queue() {
        let dispatcher = dispatcher().await;
        let id = Uuid::now_v7();
        let payload = serde_json::json!({ "tenant_id": id, "invitation_id": id, "mail_id": id });
        let queue = "portal_tenants.invitation_mail";

        let pushed = dispatcher.push(queue, Uuid::now_v7(), payload).await;
        let unknown = dispatcher
            .push("portal_tenants.nope", Uuid::now_v7(), serde_json::json!({}))
            .await;

        assert!(pushed.is_ok(), "{pushed:?}");
        assert!(matches!(unknown, Err(DispatchError::UnknownQueue(_))));
    }

    #[tokio::test]
    async fn the_relay_dispatcher_knows_the_closing_queue() {
        let dispatcher = dispatcher().await;
        let id = Uuid::now_v7();
        let payload = serde_json::json!({ "tenant_id": id, "account_id": id, "mail_id": id });

        let pushed = dispatcher
            .push("portal_tenants.closed_mail", Uuid::now_v7(), payload)
            .await;

        assert!(pushed.is_ok(), "{pushed:?}");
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
