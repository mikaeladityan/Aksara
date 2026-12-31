use std::time::Duration;

use serde::Serialize;
use sqlx::{PgExecutor, PgPool};
use tokio::time::timeout;
use uuid::Uuid;

/// Records a job in the caller's transaction. The relay pushes it to Redis after commit.
pub async fn enqueue<T: Serialize>(
    db: impl PgExecutor<'_>,
    queue: &str,
    payload: &T,
) -> sqlx::Result<()> {
    let payload =
        serde_json::to_value(payload).map_err(|err| sqlx::Error::Encode(Box::new(err)))?;
    sqlx::query!(
        "INSERT INTO outbox_jobs (id, queue, payload) VALUES ($1, $2, $3)",
        Uuid::now_v7(),
        queue,
        payload,
    )
    .execute(db)
    .await?;
    Ok(())
}

/// Records a job that the relay pushes only after `delay`, for a retry that must wait longer
/// than the queue waits.
pub async fn enqueue_after<T: Serialize>(
    db: impl PgExecutor<'_>,
    queue: &str,
    payload: &T,
    delay: Duration,
) -> sqlx::Result<()> {
    let payload =
        serde_json::to_value(payload).map_err(|err| sqlx::Error::Encode(Box::new(err)))?;
    sqlx::query!(
        "INSERT INTO outbox_jobs (id, queue, payload, run_after)
         VALUES ($1, $2, $3, now() + make_interval(secs => $4))",
        Uuid::now_v7(),
        queue,
        payload,
        delay.as_secs_f64(),
    )
    .execute(db)
    .await?;
    Ok(())
}

/// Records several jobs of one queue in the caller's transaction, with one statement (D09).
pub async fn enqueue_many<T: Serialize>(
    db: impl PgExecutor<'_>,
    queue: &str,
    payloads: &[T],
) -> sqlx::Result<()> {
    let payloads = payloads
        .iter()
        .map(serde_json::to_value)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|err| sqlx::Error::Encode(Box::new(err)))?;
    // The v7 ids keep the order of the slice.
    let ids: Vec<Uuid> = payloads.iter().map(|_| Uuid::now_v7()).collect();
    sqlx::query!(
        "INSERT INTO outbox_jobs (id, queue, payload)
         SELECT id, $2, payload FROM UNNEST($1::uuid[], $3::jsonb[]) AS job (id, payload)",
        &ids,
        queue,
        &payloads,
    )
    .execute(db)
    .await?;
    Ok(())
}

/// Rows claimed per relay run.
const BATCH: i64 = 100;

/// Longest wait for one push (C04). No transaction is open while it waits.
pub const PUSH_TIMEOUT: Duration = Duration::from_secs(5);

/// Sent rows older than this many days are purged.
const RETAIN_SENT_DAYS: i32 = 7;

/// Hands one outbox row to its queue. `jobs.rs` builds the one real dispatcher of the app (N9).
/// `key` is the outbox id: the push must use it as the idempotency key, so a push that is
/// repeated after a relay crash makes no second job (J03).
pub trait Dispatch: Send + Sync {
    fn push(
        &self,
        queue: &str,
        key: Uuid,
        payload: serde_json::Value,
    ) -> impl Future<Output = Result<(), DispatchError>> + Send;
}

#[derive(Debug, thiserror::Error)]
pub enum DispatchError {
    #[error("unknown queue {0:?}")]
    UnknownQueue(String),
    #[error("payload does not match the queue: {0}")]
    Payload(String),
    #[error("push failed: {0}")]
    Push(String),
}

/// What one relay run did.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct RelayReport {
    pub sent: u32,
    pub failed: u32,
}

/// A claimed row stays out of other relay runs for this long. Longer than a whole batch of pushes
/// (`BATCH` × `PUSH_TIMEOUT` in the worst case would be 500 s; one run pushes in sequence), so a
/// live run never sees its own rows claimed twice. A crashed run's rows come back after it.
const CLAIM_LEASE_SECS: f64 = 600.0;

/// Pushes the due rows and purges old sent rows. Runs on the schedule `outbox.relay`.
///
/// Three steps, so no transaction is open while a push waits (C04, D03, S22): claim the batch in
/// one short statement, push each row with no transaction, then record the outcomes with one
/// statement per kind (D09). A crash after a push and before the record repeats the push after the
/// lease; the outbox id is the idempotency key, so the queue keeps one job (J03).
pub async fn relay_once(
    db: &PgPool,
    dispatch: &impl Dispatch,
    push_timeout: Duration,
) -> sqlx::Result<RelayReport> {
    let rows = claim_batch(db).await?;
    let outcomes = push_all(rows, dispatch, push_timeout).await;
    let report = record_outcomes(db, &outcomes).await?;
    purge_sent(db).await?;
    Ok(report)
}

struct Claimed {
    id: Uuid,
    queue: String,
    payload: serde_json::Value,
}

/// The pushed ids and the failed ids with their error text.
#[derive(Default)]
struct Outcomes {
    sent: Vec<Uuid>,
    failed: Vec<Uuid>,
    errors: Vec<String>,
}

/// One statement: the due rows, locked against a parallel run, moved past the lease and returned.
async fn claim_batch(db: impl PgExecutor<'_>) -> sqlx::Result<Vec<Claimed>> {
    sqlx::query_as!(
        Claimed,
        "WITH due AS (
             SELECT id FROM outbox_jobs
              WHERE sent_at IS NULL AND run_after <= now()
              ORDER BY run_after
              LIMIT $1
              FOR UPDATE SKIP LOCKED
         )
         UPDATE outbox_jobs o SET run_after = now() + make_interval(secs => $2)
           FROM due WHERE o.id = due.id
         RETURNING o.id, o.queue, o.payload",
        BATCH,
        CLAIM_LEASE_SECS,
    )
    .fetch_all(db)
    .await
}

/// Pushes each row with its own timeout and no database connection held.
async fn push_all(
    rows: Vec<Claimed>,
    dispatch: &impl Dispatch,
    push_timeout: Duration,
) -> Outcomes {
    let mut outcomes = Outcomes::default();
    for row in rows {
        let pushed =
            match timeout(push_timeout, dispatch.push(&row.queue, row.id, row.payload)).await {
                Ok(result) => result,
                Err(_) => Err(DispatchError::Push("timed out".to_owned())),
            };
        match pushed {
            Ok(()) => outcomes.sent.push(row.id),
            Err(error) => {
                tracing::error!(outbox_id = %row.id, queue = %row.queue, %error, "outbox push failed");
                outcomes.failed.push(row.id);
                outcomes.errors.push(error.to_string());
            }
        }
    }
    outcomes
}

/// Two statements whatever the batch size: the sent ids, and the failed ids with their backoff.
async fn record_outcomes(db: &PgPool, outcomes: &Outcomes) -> sqlx::Result<RelayReport> {
    sqlx::query!(
        // `run_after` drops the claim lease, so a sent row reads as due at the time it was sent.
        "UPDATE outbox_jobs SET sent_at = now(), run_after = now() WHERE id = ANY($1)",
        &outcomes.sent,
    )
    .execute(db)
    .await?;
    // Backoff doubles per attempt from 5 s up to 1 h. The exponent is clamped, so a row with many
    // attempts cannot overflow `power` and fail the whole batch.
    sqlx::query!(
        "UPDATE outbox_jobs o
            SET attempts = o.attempts + 1,
                last_error = left(f.error, 2000),
                run_after = now() + make_interval(
                    secs => LEAST(5.0::float8 * power(2::float8, LEAST(o.attempts, 20)::float8), 3600.0::float8))
           FROM UNNEST($1::uuid[], $2::text[]) AS f(id, error)
          WHERE o.id = f.id",
        &outcomes.failed,
        &outcomes.errors,
    )
    .execute(db)
    .await?;
    Ok(RelayReport {
        sent: u32::try_from(outcomes.sent.len()).unwrap_or(u32::MAX),
        failed: u32::try_from(outcomes.failed.len()).unwrap_or(u32::MAX),
    })
}

/// Deletes sent rows older than 7 days, in batches (D11).
async fn purge_sent(db: &PgPool) -> sqlx::Result<u64> {
    let mut total = 0;
    loop {
        let purged = sqlx::query!(
            "DELETE FROM outbox_jobs WHERE id IN (
                 SELECT id FROM outbox_jobs
                 WHERE sent_at < now() - make_interval(days => $1)
                 LIMIT $2)",
            RETAIN_SENT_DAYS,
            BATCH,
        )
        .execute(db)
        .await?
        .rows_affected();
        total += purged;
        if purged < BATCH as u64 {
            return Ok(total);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{collections::HashMap, sync::Mutex, time::Duration};

    use serde::Serialize;
    use serde_json::json;
    use sqlx::PgPool;
    use uuid::Uuid;

    use super::{
        Dispatch, DispatchError, RelayReport, claim_batch, enqueue, enqueue_after, push_all,
        relay_once,
    };
    use crate::test_support::{count_queries, one_connection_runtime_role_pool, runtime_role_pool};

    #[derive(Serialize)]
    struct Payload {
        id: Uuid,
    }

    #[derive(Clone, Copy)]
    enum Mode {
        Accept,
        Fail,
        Unknown,
        /// An error text above the column limit.
        LongError,
        /// Never answers, like a Redis that accepted the connection and went silent.
        Hang,
    }

    /// Like `JobQueue`: one job per idempotency key.
    struct TestDispatch {
        mode: Mutex<Mode>,
        /// Number of `push` calls, duplicates included.
        calls: Mutex<u32>,
        jobs: Mutex<HashMap<Uuid, serde_json::Value>>,
    }

    impl TestDispatch {
        fn new(mode: Mode) -> Self {
            Self {
                mode: Mutex::new(mode),
                calls: Mutex::new(0),
                jobs: Mutex::new(HashMap::new()),
            }
        }

        fn calls(&self) -> u32 {
            *self.calls.lock().unwrap()
        }

        fn jobs(&self) -> usize {
            self.jobs.lock().unwrap().len()
        }
    }

    impl Dispatch for TestDispatch {
        async fn push(
            &self,
            _queue: &str,
            key: Uuid,
            payload: serde_json::Value,
        ) -> Result<(), DispatchError> {
            *self.calls.lock().unwrap() += 1;
            let mode = *self.mode.lock().unwrap();
            match mode {
                Mode::Accept => {
                    self.jobs.lock().unwrap().entry(key).or_insert(payload);
                    Ok(())
                }
                Mode::Fail => Err(DispatchError::Push("redis down".to_owned())),
                Mode::LongError => Err(DispatchError::Push("x".repeat(5_000))),
                Mode::Unknown => Err(DispatchError::UnknownQueue("nope.job".to_owned())),
                Mode::Hang => std::future::pending().await,
            }
        }
    }

    const TIMEOUT: Duration = Duration::from_millis(100);

    async fn seed(pool: &PgPool) -> Uuid {
        let id = Uuid::now_v7();
        enqueue(&runtime_role_pool(pool), "tests.job", &Payload { id })
            .await
            .unwrap();
        sqlx::query_scalar("SELECT id FROM outbox_jobs WHERE payload = $1")
            .bind(json!({ "id": id }))
            .fetch_one(pool)
            .await
            .unwrap()
    }

    async fn state(pool: &PgPool, id: Uuid) -> (bool, i32, bool) {
        sqlx::query_as(
            "SELECT sent_at IS NOT NULL, attempts, run_after > now() FROM outbox_jobs WHERE id = $1",
        )
        .bind(id)
        .fetch_one(pool)
        .await
        .unwrap()
    }

    #[sqlx::test(migrations = "../../apps/core-api/migrations")]
    async fn a_delayed_row_waits_for_its_time(pool: PgPool) {
        let db = runtime_role_pool(&pool);
        let id = Uuid::now_v7();
        enqueue_after(&db, "tests.job", &Payload { id }, Duration::from_secs(120))
            .await
            .unwrap();

        let report = relay_once(&db, &TestDispatch::new(Mode::Accept), TIMEOUT)
            .await
            .unwrap();

        assert_eq!(report, RelayReport::default());
        let pause: f64 = sqlx::query_scalar(
            "SELECT extract(epoch FROM run_after - created_at)::float8 FROM outbox_jobs",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        assert!((119.0..=121.0).contains(&pause), "{pause}");
    }

    #[sqlx::test(migrations = "../../apps/core-api/migrations")]
    async fn relay_pushes_a_pending_row_once_and_marks_it_sent(pool: PgPool) {
        let id = seed(&pool).await;
        let dispatch = TestDispatch::new(Mode::Accept);

        let first = relay_once(&runtime_role_pool(&pool), &dispatch, TIMEOUT)
            .await
            .unwrap();
        let second = relay_once(&runtime_role_pool(&pool), &dispatch, TIMEOUT)
            .await
            .unwrap();

        assert_eq!(first, RelayReport { sent: 1, failed: 0 });
        assert_eq!(second, RelayReport::default());
        assert_eq!(dispatch.calls(), 1);
        assert_eq!(state(&pool, id).await, (true, 0, false));
    }

    #[sqlx::test(migrations = "../../apps/core-api/migrations")]
    async fn push_failure_counts_an_attempt_delays_the_row_and_keeps_it(pool: PgPool) {
        let id = seed(&pool).await;
        let dispatch = TestDispatch::new(Mode::Fail);

        let report = relay_once(&runtime_role_pool(&pool), &dispatch, TIMEOUT)
            .await
            .unwrap();
        let again = relay_once(&runtime_role_pool(&pool), &dispatch, TIMEOUT)
            .await
            .unwrap();

        assert_eq!(report, RelayReport { sent: 0, failed: 1 });
        assert_eq!(
            again,
            RelayReport::default(),
            "the backoff holds the row back"
        );
        assert_eq!(state(&pool, id).await, (false, 1, true));
        let error: Option<String> =
            sqlx::query_scalar("SELECT last_error FROM outbox_jobs WHERE id = $1")
                .bind(id)
                .fetch_one(&pool)
                .await
                .unwrap();
        assert!(error.unwrap().contains("redis down"));
    }

    /// The column holds 2000 characters. A longer text must not fail the update of the batch.
    #[sqlx::test(migrations = "../../apps/core-api/migrations")]
    async fn a_long_error_text_is_cut(pool: PgPool) {
        let id = seed(&pool).await;

        let report = relay_once(
            &runtime_role_pool(&pool),
            &TestDispatch::new(Mode::LongError),
            TIMEOUT,
        )
        .await
        .unwrap();

        assert_eq!(report, RelayReport { sent: 0, failed: 1 });
        assert_eq!(state(&pool, id).await, (false, 1, true));
    }

    /// A row with a very high `attempts` must not overflow the backoff and fail the batch.
    #[sqlx::test(migrations = "../../apps/core-api/migrations")]
    async fn backoff_of_a_row_with_many_attempts_is_capped(pool: PgPool) {
        let id = seed(&pool).await;
        sqlx::query("UPDATE outbox_jobs SET attempts = 2000 WHERE id = $1")
            .bind(id)
            .execute(&pool)
            .await
            .unwrap();

        let report = relay_once(
            &runtime_role_pool(&pool),
            &TestDispatch::new(Mode::Fail),
            TIMEOUT,
        )
        .await
        .unwrap();

        assert_eq!(report, RelayReport { sent: 0, failed: 1 });
        let hours: f64 = sqlx::query_scalar(
            "SELECT (extract(epoch FROM run_after - now()) / 3600)::float8 FROM outbox_jobs WHERE id = $1",
        )
        .bind(id)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert!(hours > 0.9 && hours <= 1.0, "capped near 1 h, got {hours}");
    }

    #[sqlx::test(migrations = "../../apps/core-api/migrations")]
    async fn unknown_queue_is_recorded_not_a_panic(pool: PgPool) {
        let id = seed(&pool).await;
        let dispatch = TestDispatch::new(Mode::Unknown);

        let report = relay_once(&runtime_role_pool(&pool), &dispatch, TIMEOUT)
            .await
            .unwrap();

        assert_eq!(report, RelayReport { sent: 0, failed: 1 });
        assert_eq!(state(&pool, id).await, (false, 1, true));
    }

    #[sqlx::test(migrations = "../../apps/core-api/migrations")]
    async fn sent_rows_older_than_7_days_are_purged(pool: PgPool) {
        let old = seed(&pool).await;
        let recent = seed(&pool).await;
        let pending = seed(&pool).await;
        sqlx::query("UPDATE outbox_jobs SET sent_at = now() - interval '8 days' WHERE id = $1")
            .bind(old)
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query("UPDATE outbox_jobs SET sent_at = now() - interval '6 days' WHERE id = $1")
            .bind(recent)
            .execute(&pool)
            .await
            .unwrap();

        relay_once(
            &runtime_role_pool(&pool),
            &TestDispatch::new(Mode::Fail),
            TIMEOUT,
        )
        .await
        .unwrap();

        let left: Vec<Uuid> = sqlx::query_scalar("SELECT id FROM outbox_jobs ORDER BY id")
            .fetch_all(&pool)
            .await
            .unwrap();
        assert_eq!(left, [recent, pending]);
    }

    /// C04: a dispatcher that never answers must not stall the relay.
    #[sqlx::test(migrations = "../../apps/core-api/migrations")]
    async fn a_push_that_never_answers_times_out_and_the_relay_goes_on(pool: PgPool) {
        let stuck = seed(&pool).await;
        let dispatch = TestDispatch::new(Mode::Hang);

        let report = relay_once(&runtime_role_pool(&pool), &dispatch, TIMEOUT)
            .await
            .unwrap();
        assert_eq!(report, RelayReport { sent: 0, failed: 1 });
        assert_eq!(state(&pool, stuck).await, (false, 1, true));

        // The next row is still tried in the same run: two rows, two calls.
        let second = seed(&pool).await;
        sqlx::query("UPDATE outbox_jobs SET run_after = now() - interval '1 second'")
            .execute(&pool)
            .await
            .unwrap();
        let before = dispatch.calls();
        let report = relay_once(&runtime_role_pool(&pool), &dispatch, TIMEOUT)
            .await
            .unwrap();
        assert_eq!(report, RelayReport { sent: 0, failed: 2 });
        assert_eq!(dispatch.calls() - before, 2);
        assert_eq!(state(&pool, second).await, (false, 1, true));
        assert_eq!(state(&pool, stuck).await, (false, 2, true));
    }

    /// J03: the push succeeds and the run dies before it records `sent_at`. After the lease the
    /// next run pushes the row again with the same key, and the queue keeps one job.
    #[sqlx::test(migrations = "../../apps/core-api/migrations")]
    async fn a_run_that_dies_after_the_push_pushes_again_with_the_same_key(pool: PgPool) {
        let id = seed(&pool).await;
        let dispatch = TestDispatch::new(Mode::Accept);

        let rows = claim_batch(&runtime_role_pool(&pool)).await.unwrap();
        let outcomes = push_all(rows, &dispatch, TIMEOUT).await;
        assert_eq!(outcomes.sent, [id]);
        // The run dies here: no `record_outcomes`. The lease keeps the row out of the next run.
        assert_eq!(
            relay_once(&runtime_role_pool(&pool), &dispatch, TIMEOUT)
                .await
                .unwrap(),
            RelayReport::default()
        );
        sqlx::query("UPDATE outbox_jobs SET run_after = now() - interval '1 second'")
            .execute(&pool)
            .await
            .unwrap();

        relay_once(&runtime_role_pool(&pool), &dispatch, TIMEOUT)
            .await
            .unwrap();

        assert_eq!(dispatch.calls(), 2, "the row was pushed again");
        assert_eq!(dispatch.jobs(), 1, "one job for the key, the outbox id");
        assert!(dispatch.jobs.lock().unwrap().contains_key(&id));
        assert_eq!(state(&pool, id).await, (true, 0, false));
    }

    /// Pushes after checking that no transaction of this database is open (C04, D03, S22).
    struct NoOpenTransaction(PgPool);

    impl Dispatch for NoOpenTransaction {
        async fn push(
            &self,
            _queue: &str,
            _key: Uuid,
            _payload: serde_json::Value,
        ) -> Result<(), DispatchError> {
            let open: i64 = sqlx::query_scalar(
                "SELECT count(*) FROM pg_stat_activity
                  WHERE datname = current_database() AND state LIKE 'idle in transaction%'",
            )
            .fetch_one(&self.0)
            .await
            .unwrap();
            if open == 0 {
                Ok(())
            } else {
                Err(DispatchError::Push(format!(
                    "{open} transaction(s) open during the push"
                )))
            }
        }
    }

    /// S2-F1: the push runs outside any transaction, so a slow Redis holds no row lock and no
    /// session past `idle_in_transaction_session_timeout`.
    #[sqlx::test(migrations = "../../apps/core-api/migrations")]
    async fn the_push_runs_with_no_transaction_open(pool: PgPool) {
        seed(&pool).await;
        seed(&pool).await;

        let report = relay_once(
            &runtime_role_pool(&pool),
            &NoOpenTransaction(pool.clone()),
            TIMEOUT,
        )
        .await
        .unwrap();

        assert_eq!(report, RelayReport { sent: 2, failed: 0 });
    }

    /// S2-F2, D09, T09: the statements of a run do not grow with the number of rows.
    #[sqlx::test(migrations = "../../apps/core-api/migrations")]
    async fn a_relay_run_costs_the_same_statements_for_1_and_20_rows(pool: PgPool) {
        let dispatch = TestDispatch::new(Mode::Accept);
        let app = one_connection_runtime_role_pool(&pool).await;
        relay_once(&app, &dispatch, TIMEOUT).await.unwrap(); // warm-up
        seed(&pool).await;
        let (_, one) = count_queries(relay_once(&app, &dispatch, TIMEOUT)).await;
        for _ in 0..20 {
            seed(&pool).await;
        }
        let (report, twenty) = count_queries(relay_once(&app, &dispatch, TIMEOUT)).await;

        assert_eq!(
            report.unwrap(),
            RelayReport {
                sent: 20,
                failed: 0
            }
        );
        assert_eq!(twenty, one, "statements per run");
    }

    #[sqlx::test(migrations = "../../apps/core-api/migrations")]
    async fn enqueue_stores_a_pending_row_with_the_json_payload(pool: PgPool) {
        let id = Uuid::now_v7();
        enqueue(&runtime_role_pool(&pool), "tests.job", &Payload { id })
            .await
            .unwrap();

        let row = sqlx::query!("SELECT queue, payload, attempts, sent_at FROM outbox_jobs")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(row.queue, "tests.job");
        assert_eq!(row.payload, json!({ "id": id }));
        assert_eq!(row.attempts, 0);
        assert!(row.sent_at.is_none());
    }
}
