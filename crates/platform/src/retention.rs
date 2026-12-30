//! Soft-delete lifecycle: archive, then purge (D11). See backend-database → soft-delete.md.

use sqlx::{AssertSqlSafe, PgPool};

pub struct RetentionPolicy {
    pub table: &'static str,     // "products"
    pub archive_after_days: i32, // move to <table>_deleted after this many days
    pub purge_after_days: i32,   // delete from <table>_deleted after this many days
    /// Extra SQL predicate that excludes rows still referenced by other tables.
    /// Written by the owning module, for example:
    /// "NOT EXISTS (SELECT 1 FROM order_lines l WHERE l.product_id = t.id)"
    pub still_referenced_guard: Option<&'static str>,
}

const BATCH_SIZE: i64 = 1_000;

/// Archives, then purges, every table of `policies` in batches. Safe to repeat (J03).
pub async fn run_all(db: &PgPool, policies: &[&RetentionPolicy]) -> anyhow::Result<()> {
    for policy in policies {
        let started = std::time::Instant::now();
        let archived = archive(db, policy).await?;
        let purged = purge(db, policy).await?;
        tracing::info!(table = policy.table, archived, purged, elapsed = ?started.elapsed(), "retention run");
    }
    Ok(())
}

async fn archive(db: &PgPool, policy: &RetentionPolicy) -> anyhow::Result<u64> {
    let t = policy.table;
    let guard = policy
        .still_referenced_guard
        .map(|g| format!("AND {g}"))
        .unwrap_or_default();
    // Table name and guard are code-defined constants, never user input (D04).
    let sql = format!(
        "WITH moved AS (DELETE FROM {t} t WHERE t.id IN (SELECT id FROM {t} t \
         WHERE t.deleted_at < now() - make_interval(days => $1) {guard} \
         ORDER BY t.deleted_at LIMIT $2 FOR UPDATE SKIP LOCKED) RETURNING t.*) \
         INSERT INTO {t}_deleted SELECT moved.*, now() FROM moved"
    );
    run_batches(db, &sql, policy.archive_after_days).await
}

async fn purge(db: &PgPool, policy: &RetentionPolicy) -> anyhow::Result<u64> {
    let t = policy.table;
    // Table name is a code-defined constant, never user input (D04).
    let sql = format!(
        "DELETE FROM {t}_deleted WHERE id IN (SELECT id FROM {t}_deleted \
         WHERE archived_at < now() - make_interval(days => $1) ORDER BY archived_at LIMIT $2)"
    );
    run_batches(db, &sql, policy.purge_after_days).await
}

/// Each statement is its own transaction, so no lock is held for long.
async fn run_batches(db: &PgPool, sql: &str, days: i32) -> anyhow::Result<u64> {
    let mut total = 0;
    loop {
        let rows = sqlx::query(AssertSqlSafe(sql.to_owned()))
            .bind(days)
            .bind(BATCH_SIZE)
            .execute(db)
            .await?
            .rows_affected();
        if rows == 0 {
            return Ok(total);
        }
        total += rows;
    }
}

#[cfg(test)]
mod tests {
    use sqlx::PgPool;

    use crate::test_support::runtime_role_pool;

    #[sqlx::test(migrations = "../../apps/core-api/migrations")]
    async fn run_all_without_policies_succeeds(pool: PgPool) {
        super::run_all(&runtime_role_pool(&pool), &[])
            .await
            .unwrap();
    }
}
