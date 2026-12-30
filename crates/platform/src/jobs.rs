//! Producer side of the queues. Modules enqueue through `JobQueue`; only this file and the
//! `jobs.rs` files call `apalis` directly, so an API change touches few places.

use std::time::Duration;

use apalis::prelude::{AbortError, BoxDynError, TaskBuilder, TaskSink};
use apalis_redis::{Config, RedisStorage};
use redis::aio::ConnectionManager;
use serde::{Serialize, de::DeserializeOwned};

/// Producer handle for one queue. Cheap to clone.
pub struct JobQueue<T> {
    storage: RedisStorage<T>,
}

impl<T> Clone for JobQueue<T> {
    fn clone(&self) -> Self {
        Self {
            storage: self.storage.clone(),
        }
    }
}

impl<T> JobQueue<T>
where
    T: Serialize + DeserializeOwned + Send + Sync + Unpin + 'static,
{
    /// `queue` follows `<module>.<job>` (J07).
    ///
    /// Keep `persist_results` at its default (`true`): it also controls the ack. With `false`,
    /// a finished task never leaves the in-flight set, is never retried or dead-lettered, and
    /// runs again after a worker restart (apalis-core `TaskPersistService::should_ack`).
    ///
    /// Always set `idempotency_ttl`. apalis-redis sends `None` as `0`, and its push script then
    /// runs `EXPIRE key 0`, which deletes the key at once: deduplication would never work (J03).
    pub fn new(redis: ConnectionManager, queue: &str) -> Self {
        let config = Config::default()
            .queue(queue)
            .idempotency_ttl(Some(IDEMPOTENCY_TTL));
        Self {
            storage: RedisStorage::new(redis).with_config(config),
        }
    }

    /// Storage for the worker that consumes this queue.
    pub fn storage(&self) -> RedisStorage<T> {
        self.storage.clone()
    }

    /// Pushes one job. Use the outbox instead when the job follows a DB change (J02).
    pub async fn enqueue(&self, job: T, options: EnqueueOptions) -> Result<(), EnqueueError> {
        let mut builder = TaskBuilder::new(job);
        if let Some(key) = options.idempotency_key {
            builder = builder.idempotency_key(key);
        }
        if let Some(delay) = options.delay {
            builder = builder.run_after(delay);
        }
        let mut storage = self.storage.clone();
        storage
            .push_task(builder.build())
            .await
            .map_err(|err| EnqueueError(err.to_string()))
    }
}

/// How long a duplicate push with the same idempotency key is ignored (J03).
pub const IDEMPOTENCY_TTL: Duration = Duration::from_secs(24 * 60 * 60);

#[derive(Debug, Default)]
pub struct EnqueueOptions {
    /// Duplicate pushes with the same key within the idempotency TTL are ignored (J03).
    pub idempotency_key: Option<String>,
    pub delay: Option<Duration>,
}

#[derive(Debug, thiserror::Error)]
#[error("could not enqueue job: {0}")]
pub struct EnqueueError(String);

/// Marks an error as permanent: the task becomes `Killed` and goes to the dead set without
/// another attempt (J05).
pub fn permanent(err: impl Into<BoxDynError>) -> BoxDynError {
    Box::new(AbortError::new(err))
}

/// Attempts before a transient failure becomes permanent (J05).
pub const MAX_ATTEMPTS: usize = 5;

/// The only retry owner (J05). apalis-redis re-schedules every `Failed` task by itself (its
/// result script retries while `attempt < 25`, with a short linear delay), so do not add
/// apalis `.retry(..)` layers on top. Call this in the handler with the task's `Attempt`:
/// before `MAX_ATTEMPTS`, a transient error is returned as-is and Redis re-schedules it; at
/// `MAX_ATTEMPTS` it becomes permanent.
pub fn give_up_after(attempt: &apalis::prelude::Attempt, err: BoxDynError) -> BoxDynError {
    if err.downcast_ref::<AbortError>().is_some() || attempt.current() + 1 >= MAX_ATTEMPTS {
        permanent(err)
    } else {
        err
    }
}

#[cfg(test)]
mod tests {
    use apalis::prelude::{AbortError, Attempt, BoxDynError};

    use super::{MAX_ATTEMPTS, give_up_after};

    fn transient() -> BoxDynError {
        "connection reset".into()
    }

    #[test]
    fn transient_error_before_the_last_attempt_stays_retryable() {
        let err = give_up_after(&Attempt::new_with_value(0), transient());
        assert!(err.downcast_ref::<AbortError>().is_none());
    }

    #[test]
    fn transient_error_on_the_last_attempt_becomes_permanent() {
        let err = give_up_after(&Attempt::new_with_value(MAX_ATTEMPTS - 1), transient());
        assert!(err.downcast_ref::<AbortError>().is_some());
    }

    #[test]
    fn permanent_error_stays_permanent_on_the_first_attempt() {
        let err = give_up_after(&Attempt::new_with_value(0), super::permanent(transient()));
        assert!(err.downcast_ref::<AbortError>().is_some());
    }
}
