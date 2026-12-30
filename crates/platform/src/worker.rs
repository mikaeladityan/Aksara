//! Supervision of the queue workers: a dead worker restarts within a budget, then the process ends.

use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

use apalis::prelude::{Monitor, WorkerError};
use tokio::sync::Notify;

/// How long running jobs may finish after a shutdown starts.
pub const SHUTDOWN_TIMEOUT: Duration = Duration::from_secs(30);

/// Runs the monitor until `signal` fires or a worker fails past its restart budget. Both paths
/// start the same shutdown, so `SHUTDOWN_TIMEOUT` also bounds a shutdown after a failure.
pub async fn supervised_run(
    monitor: Monitor,
    signal: impl Future<Output = ()> + Send,
) -> anyhow::Result<()> {
    let failure = Arc::new(Failure::default());
    let monitor = supervise(monitor, failure.clone());
    monitor
        .run_with_signal(async {
            tokio::select! {
                () = signal => {}
                () = failure.notify.notified() => {}
            }
            Ok(())
        })
        .await?;
    // Read the flag, not the select: the monitor drops the signal future when its last worker
    // ends first, so the select may never see the notification.
    if failure.happened.load(Ordering::SeqCst) {
        anyhow::bail!("a queue worker failed past its restart budget");
    }
    Ok(())
}

/// A terminal worker failure: `happened` is the result, `notify` starts the shutdown.
#[derive(Default)]
struct Failure {
    happened: AtomicBool,
    notify: Notify,
}

/// Restarts after backend errors allowed inside one `RESTART_WINDOW`, across all workers. A dead
/// queue worker must not hide inside a live process: past this budget the worker binary exits
/// non-zero, so its supervisor restarts it.
const MAX_WORKER_RESTARTS: usize = 5;
/// A failure after this quiet time starts a new budget, so rare blips over days never add up.
const RESTART_WINDOW: Duration = Duration::from_secs(60);

/// Restarts a worker whose backend failed, for example after a Redis response timeout. apalis
/// does not restart a worker by default: one failed fetch ends the worker, and the process stays
/// up with no consumer on that queue. Past the budget, or on another error, the policy records
/// `failure`; the caller then shuts the monitor down.
fn supervise(monitor: Monitor, failure: Arc<Failure>) -> Monitor {
    let budget = Mutex::new(RestartBudget::default());
    monitor.should_restart(move |worker, error| {
        if is_missed_tick(error) {
            tracing::info!(worker = worker.name(), error = %error, "missed a cron tick; restarting");
            return true;
        }
        let restart = matches!(error, WorkerError::BackendError(_))
            && budget
                .lock()
                .is_ok_and(|mut budget| budget.take(Instant::now()));
        if restart {
            tracing::warn!(worker = worker.name(), error = %error, "restarting worker");
            return true;
        }
        tracing::error!(worker = worker.name(), error = %error, "worker failed; stopping");
        failure.happened.store(true, Ordering::SeqCst);
        // `notify_one` keeps the permit when the caller is not waiting yet.
        failure.notify.notify_one();
        false
    })
}

/// A cron worker polled after its tick time, for example on a busy host. apalis-cron then ends
/// the worker with `OutOfRange`; a restart computes the next tick. This is not a backend
/// failure, so it does not use the restart budget.
fn is_missed_tick(error: &WorkerError) -> bool {
    matches!(
        error,
        WorkerError::BackendError(source)
            if matches!(source.downcast_ref(), Some(apalis_cron::Error::OutOfRange { .. }))
    )
}

/// Restarts used since the first failure of the current window.
#[derive(Default)]
struct RestartBudget {
    window_start: Option<Instant>,
    used: usize,
}

impl RestartBudget {
    /// Takes one restart at `now`; `false` when the window has none left.
    fn take(&mut self, now: Instant) -> bool {
        let expired = self
            .window_start
            .is_none_or(|start| now.duration_since(start) >= RESTART_WINDOW);
        if expired {
            self.window_start = Some(now);
            self.used = 0;
        }
        if self.used >= MAX_WORKER_RESTARTS {
            return false;
        }
        self.used += 1;
        true
    }
}

#[cfg(test)]
mod tests {
    use std::{
        io,
        sync::{
            Arc,
            atomic::{AtomicUsize, Ordering},
        },
        time::{Duration, Instant},
    };

    use apalis::prelude::{BoxDynError, Data, Monitor, WorkerBuilder};
    use futures::{
        StreamExt,
        stream::{self, BoxStream},
    };

    use tokio::sync::Notify;

    use super::{MAX_WORKER_RESTARTS, RESTART_WINDOW, RestartBudget, supervised_run};

    type Fetches = BoxStream<'static, Result<u32, io::Error>>;

    /// A backend whose fetch fails like a Redis response timeout, then never yields again.
    fn failing_fetch() -> Fetches {
        stream::once(async { Err(io::Error::other("timed out")) })
            .chain(stream::pending())
            .boxed()
    }

    fn one_task() -> Fetches {
        stream::once(async { Ok(7) })
            .chain(stream::pending())
            .boxed()
    }

    async fn count(_task: u32, handled: Data<Arc<AtomicUsize>>) -> Result<(), BoxDynError> {
        handled.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }

    fn monitor(handled: &Arc<AtomicUsize>, fetches: fn(usize) -> Fetches) -> Monitor {
        monitor_counting(handled, &Arc::default(), fetches)
    }

    fn monitor_counting(
        handled: &Arc<AtomicUsize>,
        starts: &Arc<AtomicUsize>,
        fetches: fn(usize) -> Fetches,
    ) -> Monitor {
        let handled = handled.clone();
        let starts = starts.clone();
        Monitor::new().register(move |restarts| {
            starts.fetch_add(1, Ordering::SeqCst);
            WorkerBuilder::new(format!("test.queue:{restarts}"))
                .backend(fetches(restarts))
                .data(handled.clone())
                .build(count)
        })
    }

    #[tokio::test]
    async fn a_worker_restarts_after_a_backend_error_and_takes_the_next_task() {
        let handled = Arc::new(AtomicUsize::new(0));
        let fetches = |restarts| {
            if restarts == 0 {
                failing_fetch()
            } else {
                one_task()
            }
        };
        let stop = Arc::new(Notify::new());
        let signal = stop.clone();
        let run = tokio::spawn(supervised_run(monitor(&handled, fetches), async move {
            signal.notified().await;
        }));

        let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
        while handled.load(Ordering::SeqCst) == 0 && tokio::time::Instant::now() < deadline {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        stop.notify_one();
        let result = tokio::time::timeout(Duration::from_secs(5), run)
            .await
            .unwrap()
            .unwrap();

        assert_eq!(handled.load(Ordering::SeqCst), 1);
        // An OS signal after a recovered failure is a clean exit.
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn a_worker_that_keeps_failing_ends_the_run_with_an_error() {
        let handled = Arc::new(AtomicUsize::new(0));
        let starts = Arc::new(AtomicUsize::new(0));
        // The production monitor has a shutdown timeout; it changes how the run ends.
        let monitor = monitor_counting(&handled, &starts, |_| failing_fetch())
            .shutdown_timeout(Duration::from_millis(200));

        // Without the policy the run would wait for this worker forever.
        let result = tokio::time::timeout(
            Duration::from_secs(5),
            supervised_run(monitor, std::future::pending()),
        )
        .await
        .unwrap();

        assert!(result.is_err());
        // The first start plus one start per allowed restart.
        assert_eq!(starts.load(Ordering::SeqCst), MAX_WORKER_RESTARTS + 1);
    }

    #[test]
    fn the_restart_budget_refills_after_a_quiet_window() {
        let mut budget = RestartBudget::default();
        let start = Instant::now();
        for _ in 0..MAX_WORKER_RESTARTS {
            assert!(budget.take(start));
        }
        assert!(!budget.take(start + Duration::from_secs(1)));

        assert!(budget.take(start + RESTART_WINDOW));
    }

    /// A cron backend that missed its tick, as apalis-cron reports a late poll, then idles.
    fn missed_tick() -> BoxStream<'static, Result<u32, apalis_cron::Error>> {
        stream::once(async {
            Err(apalis_cron::Error::OutOfRange {
                duration: Duration::from_micros(277),
                tick: 0,
            })
        })
        .chain(stream::pending())
        .boxed()
    }

    fn cron_task() -> BoxStream<'static, Result<u32, apalis_cron::Error>> {
        stream::once(async { Ok(7) })
            .chain(stream::pending())
            .boxed()
    }

    #[tokio::test]
    async fn missed_cron_ticks_do_not_use_the_restart_budget() {
        let handled = Arc::new(AtomicUsize::new(0));
        let data = handled.clone();
        // More missed ticks than the budget allows, then a tick on time.
        let monitor = Monitor::new()
            .shutdown_timeout(Duration::from_millis(200))
            .register(move |restarts| {
                let backend = if restarts <= MAX_WORKER_RESTARTS + 1 {
                    missed_tick()
                } else {
                    cron_task()
                };
                WorkerBuilder::new(format!("test.cron:{restarts}"))
                    .backend(backend)
                    .data(data.clone())
                    .build(count)
            });
        let stop = Arc::new(Notify::new());
        let signal = stop.clone();
        let run = tokio::spawn(supervised_run(monitor, async move {
            signal.notified().await;
        }));

        let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
        while handled.load(Ordering::SeqCst) == 0 && tokio::time::Instant::now() < deadline {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        stop.notify_one();
        let result = tokio::time::timeout(Duration::from_secs(5), run)
            .await
            .unwrap()
            .unwrap();

        assert_eq!(handled.load(Ordering::SeqCst), 1);
        assert!(result.is_ok());
    }

    async fn stuck(_task: u32, busy: Data<Arc<AtomicUsize>>) -> Result<(), BoxDynError> {
        busy.fetch_add(1, Ordering::SeqCst);
        std::future::pending().await
    }

    #[tokio::test]
    async fn a_failed_worker_ends_the_process_within_the_shutdown_timeout() {
        let handled = Arc::new(AtomicUsize::new(0));
        let busy = Arc::new(AtomicUsize::new(0));
        // The relay holds a task that never ends; mail fails past its budget only after that.
        let late_failure = |_| {
            stream::once(async {
                tokio::time::sleep(Duration::from_millis(300)).await;
                Err(io::Error::other("timed out"))
            })
            .chain(stream::pending())
            .boxed()
        };
        let busy_data = busy.clone();
        let monitor = monitor(&handled, late_failure)
            .shutdown_timeout(Duration::from_millis(200))
            .register(move |_| {
                WorkerBuilder::new("test.busy")
                    .backend(one_task())
                    .data(busy_data.clone())
                    .build(stuck)
            });

        let result = tokio::time::timeout(
            Duration::from_secs(5),
            supervised_run(monitor, std::future::pending()),
        )
        .await
        .expect("the worker process must not hang after a terminal failure");

        assert_eq!(busy.load(Ordering::SeqCst), 1);
        assert!(result.is_err());
    }
}
