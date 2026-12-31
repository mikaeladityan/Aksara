use std::hash::Hash;

use sqlx::{PgExecutor, PgPool};
use uuid::Uuid;

use crate::{auth::Actor, request_id};

/// Rows per statement of the retention run. The database function caps it too.
const PURGE_BATCH: i32 = 1_000;

/// One audit row. `action` is "<module>.<verb>", for example "products.delete".
pub struct AuditEntry<'a> {
    actor_id: Uuid,
    actor_type: ActorType,
    action: &'a str,
    entity_id: Uuid,
    payload: Option<serde_json::Value>,
    tenant_id: Option<Uuid>,
}

/// A person, or a job without a person.
#[derive(Debug, Clone, Copy, sqlx::Type)]
#[sqlx(type_name = "audit_actor_type", rename_all = "snake_case")]
enum ActorType {
    User,
    System,
}

impl<'a> AuditEntry<'a> {
    pub fn new<P: Copy + Eq + Hash>(actor: &Actor<P>, action: &'a str, entity_id: Uuid) -> Self {
        Self {
            actor_id: actor.user_id(),
            actor_type: if actor.is_system() {
                ActorType::System
            } else {
                ActorType::User
            },
            action,
            entity_id,
            payload: None,
            tenant_id: None,
        }
    }

    /// The Tenant of the change. A reader of its history filters by it (S09).
    #[must_use]
    pub fn for_tenant(mut self, tenant_id: Uuid) -> Self {
        self.tenant_id = Some(tenant_id);
        self
    }

    /// Attaches the changed fields. Do not include secrets or personal data the audit reader does not need.
    #[must_use]
    pub fn with_payload(mut self, payload: serde_json::Value) -> Self {
        self.payload = Some(payload);
        self
    }
}

/// Inserts the entry with the id of the running request. Call it with the same transaction as the change it records.
pub async fn record(db: impl PgExecutor<'_>, entry: AuditEntry<'_>) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO audit_logs (id, actor_id, actor_type, action, entity_id, payload, request_id, tenant_id)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
        Uuid::now_v7(),
        entry.actor_id,
        entry.actor_type as ActorType,
        entry.action,
        entry.entity_id,
        entry.payload,
        request_id::current(),
        entry.tenant_id,
    )
    .execute(db)
    .await?;
    Ok(())
}

/// Deletes rows older than two years, in batches (D11). The runtime role cannot delete audit rows. The
/// database function can, and it holds the limit (S17).
pub async fn purge_expired(db: &PgPool) -> sqlx::Result<i64> {
    let mut total = 0;
    loop {
        let deleted =
            sqlx::query_scalar!(r#"SELECT purge_audit_logs($1) AS "deleted!""#, PURGE_BATCH)
                .fetch_one(db)
                .await?;
        if deleted == 0 {
            return Ok(total);
        }
        total += deleted;
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use sqlx::PgPool;
    use uuid::Uuid;

    use super::{AuditEntry, record};
    use crate::auth::Actor;

    #[sqlx::test(migrations = "../../apps/core-api/migrations")]
    async fn record_writes_one_row_with_actor_action_entity_and_payload(pool: PgPool) {
        let actor = Actor::<()>::system();
        let entity_id = Uuid::now_v7();

        let entry =
            AuditEntry::new(&actor, "tests.create", entity_id).with_payload(json!({"a": 1}));
        record(&pool, entry).await.unwrap();

        let row = sqlx::query!(
            "SELECT actor_id, action, payload FROM audit_logs WHERE entity_id = $1",
            entity_id,
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(row.actor_id, actor.user_id());
        assert_eq!(row.action, "tests.create");
        assert_eq!(row.payload, Some(json!({"a": 1})));
    }

    #[sqlx::test(migrations = "../../apps/core-api/migrations")]
    async fn record_inside_a_rolled_back_transaction_leaves_no_row(pool: PgPool) {
        let entity_id = Uuid::now_v7();
        let mut tx = pool.begin().await.unwrap();
        record(
            &mut *tx,
            AuditEntry::new(&Actor::<()>::system(), "tests.create", entity_id),
        )
        .await
        .unwrap();
        tx.rollback().await.unwrap();

        let count = sqlx::query_scalar!(
            "SELECT count(*) AS \"count!\" FROM audit_logs WHERE entity_id = $1",
            entity_id,
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(count, 0);
    }
}

#[cfg(test)]
mod context_tests {
    use sqlx::PgPool;
    use uuid::Uuid;

    use super::{AuditEntry, purge_expired, record};
    use crate::{auth::Actor, request_id, test_support::runtime_role_pool};

    async fn context(pool: &PgPool, entity_id: Uuid) -> (Option<String>, Option<String>) {
        sqlx::query_as("SELECT actor_type::text, request_id FROM audit_logs WHERE entity_id = $1")
            .bind(entity_id)
            .fetch_one(pool)
            .await
            .unwrap()
    }

    #[sqlx::test(migrations = "../../apps/core-api/migrations")]
    async fn a_row_names_the_actor_type_and_the_request(pool: PgPool) {
        let person = Actor::<()>::new(Uuid::now_v7(), [], false);
        let (inside, job) = (Uuid::now_v7(), Uuid::now_v7());

        request_id::with_id("req-12345678", async {
            record(&pool, AuditEntry::new(&person, "tests.create", inside)).await
        })
        .await
        .unwrap();
        record(
            &pool,
            AuditEntry::new(&Actor::<()>::system(), "tests.create", job),
        )
        .await
        .unwrap();

        assert_eq!(
            context(&pool, inside).await,
            (Some("user".to_owned()), Some("req-12345678".to_owned()))
        );
        assert_eq!(context(&pool, job).await, (Some("system".to_owned()), None));
    }

    #[sqlx::test(migrations = "../../apps/core-api/migrations")]
    async fn the_purge_removes_rows_older_than_two_years_only(pool: PgPool) {
        sqlx::query(
            "INSERT INTO audit_logs (id, actor_id, action, entity_id, created_at)
             SELECT uuidv7(), uuidv7(), 'tests.create', uuidv7(), now() - age
               FROM unnest(ARRAY['2 years 1 day', '3 years', '1 year 364 days', '1 minute']::interval[]) AS age",
        )
        .execute(&pool)
        .await
        .unwrap();
        let runtime = runtime_role_pool(&pool);

        assert_eq!(purge_expired(&runtime).await.unwrap(), 2);

        let (left, oldest_ok): (i64, bool) = sqlx::query_as(
            "SELECT count(*), min(created_at) > now() - interval '2 years' FROM audit_logs",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!((left, oldest_ok), (2, true));
        assert!(
            sqlx::query("DELETE FROM audit_logs")
                .execute(&runtime)
                .await
                .is_err(),
            "the runtime role still cannot delete by itself (S17)"
        );
    }
}

#[cfg(test)]
mod grant_tests {
    use sqlx::PgPool;

    /// S17: the audit migration leaves the app role append-only. The role is created once per
    /// cluster by the setup (README.md → Local setup, CI), never by a test: roles are
    /// cluster-wide, and creating one needs CREATEROLE.
    #[sqlx::test(migrations = "../../apps/core-api/migrations")]
    async fn app_role_can_insert_and_select_but_never_change_audit_rows(pool: PgPool) {
        let role_exists: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'aksara_app')",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        assert!(
            role_exists,
            "run `createuser --no-login aksara_app` once (README.md → Local setup)"
        );

        let privileges: Vec<(String, bool)> = sqlx::query_as(
            "SELECT p, has_table_privilege('aksara_app', 'audit_logs', p)
             FROM unnest(ARRAY['INSERT', 'SELECT', 'UPDATE', 'DELETE', 'TRUNCATE']) AS p",
        )
        .fetch_all(&pool)
        .await
        .unwrap();

        let granted: Vec<&str> = privileges
            .iter()
            .filter(|(_, has)| *has)
            .map(|(p, _)| p.as_str())
            .collect();
        assert_eq!(granted, ["INSERT", "SELECT"]);
    }
}
