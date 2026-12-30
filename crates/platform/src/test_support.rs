//! Helpers for the database tests of this crate and of the apps (feature `test-support`).

use std::{
    future::Future,
    sync::{
        Arc, OnceLock,
        atomic::{AtomicUsize, Ordering},
    },
};

use sqlx::{Executor, PgPool, postgres::PgPoolOptions};
use tracing::{Metadata, subscriber::Interest};
use tracing_subscriber::{
    Layer,
    layer::{Context, SubscriberExt},
};

/// sqlx 0.9 emits one event with this target for every statement it runs (`sqlx-core` logger.rs).
const SQLX_QUERY_TARGET: &str = "sqlx::query";

tokio::task_local! {
    /// The counter of the `count_queries` call that is polling the current task.
    static COUNTER: Arc<AtomicUsize>;
}

/// Adds each `sqlx::query` event to the counter of the task that emitted it.
struct QueryCounter;

impl<S: tracing::Subscriber> Layer<S> for QueryCounter {
    fn register_callsite(&self, metadata: &'static Metadata<'static>) -> Interest {
        if metadata.target() == SQLX_QUERY_TARGET {
            Interest::always()
        } else {
            // Not `never`: the interest of a callsite is one value for all threads, and `never` would
            // also hide its events from the scoped subscriber of another test (`capture_logs`).
            Interest::sometimes()
        }
    }

    fn enabled(&self, metadata: &Metadata<'_>, _ctx: Context<'_, S>) -> bool {
        metadata.target() == SQLX_QUERY_TARGET
    }

    fn on_event(&self, _event: &tracing::Event<'_>, _ctx: Context<'_, S>) {
        // Outside a `count_queries` scope there is no counter; the event is ignored on purpose.
        let _ = COUNTER.try_with(|counter| counter.fetch_add(1, Ordering::Relaxed));
    }
}

/// Installs `QueryCounter` as the global subscriber once per test binary.
///
/// It panics when another global subscriber exists: a silent 0 would make every T09
/// comparison pass (0 == 0).
///
/// A scoped subscriber (`with_subscriber`) is not enough: tests run in parallel, and a
/// callsite registered on another thread while no scoped subscriber is alive can cache
/// `Interest::never`. Then sqlx skips the event and the count is 0. A global subscriber
/// that always wants `sqlx::query` makes the interest `always` on every thread.
#[allow(
    clippy::panic,
    reason = "test helper: a second subscriber must stop the test"
)]
fn install_counter() {
    static INSTALLED: OnceLock<()> = OnceLock::new();
    INSTALLED.get_or_init(|| {
        let subscriber = tracing_subscriber::registry().with(QueryCounter);
        tracing::subscriber::set_global_default(subscriber)
            .unwrap_or_else(|err| panic!("count_queries needs the global subscriber: {err}"));
    });
}

/// Sends the events of this thread to `subscriber` until the guard drops. Use it in place of
/// `tracing::subscriber::set_default`: without a global subscriber, a callsite that another test
/// registers at the same moment can stay off for this one. A log test then misses lines, and a test
/// that finds no secret in the log passes without proof.
#[must_use = "the capture ends when the guard drops"]
pub fn capture_logs(
    subscriber: impl tracing::Subscriber + Send + Sync + 'static,
) -> tracing::subscriber::DefaultGuard {
    install_counter();
    tracing::subscriber::set_default(subscriber)
}

/// Runs `fut` and returns its output with the number of SQL statements it ran (T09).
///
/// The counter is task-local, so the count includes the statements of `fut` only, also
/// across `.await`, and never the statements of tests that run on other threads.
pub async fn count_queries<F: Future>(fut: F) -> (F::Output, usize) {
    install_counter();
    let counter = Arc::new(AtomicUsize::new(0));

    let output = COUNTER.scope(Arc::clone(&counter), fut).await;

    (output, counter.load(Ordering::Relaxed))
}

/// Returns a pool with exactly one connection to the same database as `pool` (T09).
///
/// A new connection has a cold type cache: sqlx runs extra statements to resolve a custom enum
/// type on first use. The `#[sqlx::test(migrations = "../../apps/core-api/migrations")]` pool has several connections, so a measured call can get
/// another connection than the warm-up call, and `count_queries` then counts those lookups. On
/// this pool the warm-up and the measurement share one connection, which is already open.
#[allow(
    clippy::expect_used,
    reason = "test helper: a failed connect must stop the test"
)]
pub async fn one_connection_pool(pool: &PgPool) -> PgPool {
    PgPoolOptions::new()
        .max_connections(1)
        .min_connections(1)
        .connect_with(pool.connect_options().as_ref().clone())
        .await
        .expect("connect the one-connection pool")
}

/// A pool on the same database as `pool` whose connections run as `aksara_app`, the role of
/// the API and the worker on a server (S17). The test pool keeps the owner role for fixtures and
/// assertions. The pool connects on first use, so a missing grant fails the test that needs it.
/// `SET ROLE` needs a superuser or a member of the role (README.md → Local setup).
pub fn runtime_role_pool(pool: &PgPool) -> PgPool {
    runtime_role_options(PgPoolOptions::new())
        .connect_lazy_with(pool.connect_options().as_ref().clone())
}

/// `runtime_role_pool` with exactly one open connection, for a T09 statement count: the warm-up
/// and the measurement share one connection with a warm type cache.
#[allow(
    clippy::expect_used,
    reason = "test helper: a failed connect must stop the test"
)]
pub async fn one_connection_runtime_role_pool(pool: &PgPool) -> PgPool {
    runtime_role_options(PgPoolOptions::new().max_connections(1).min_connections(1))
        .connect_with(pool.connect_options().as_ref().clone())
        .await
        .expect("connect the one-connection runtime-role pool")
}

fn runtime_role_options(options: PgPoolOptions) -> PgPoolOptions {
    options.after_connect(|conn, _| {
        Box::pin(async move {
            conn.execute("SET ROLE aksara_app").await?;
            Ok(())
        })
    })
}

/// The Redis of the tests: `REDIS_TEST_URL`, never the development index.
pub fn redis_url() -> String {
    // A missing `.env` is fine: CI sets the variable.
    let _ = dotenvy::dotenv();
    std::env::var("REDIS_TEST_URL").unwrap_or_else(|_| "redis://127.0.0.1:6379/9".to_owned())
}
