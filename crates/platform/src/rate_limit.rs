//! Fixed-window rate limit in Redis for abuse-prone endpoints (S15).
//!
//! One counter per `(scope, id)` and window. The first hit sets the expiry in the same atomic
//! pipeline as the increment, so a crash cannot leave a counter without an expiry. A Redis
//! failure is an error, never "allowed": the caller fails closed (plan N5).

use std::{future::Future, net::IpAddr, pin::Pin, time::Duration};

use redis::aio::{ConnectionLike, ConnectionManager};

use crate::error::AppError;

const KEY_PREFIX: &str = "aksara:rl";

/// Result of counting one attempt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RateLimit {
    Allowed,
    /// Over the limit. Wait `retry_after_secs` (at least 1) for the window to end.
    Blocked {
        retry_after_secs: u64,
    },
}

impl RateLimit {
    /// Allowed → `Ok`, blocked → 429 with `Retry-After`.
    pub fn enforce(self) -> Result<(), AppError> {
        match self {
            Self::Allowed => Ok(()),
            Self::Blocked { retry_after_secs } => {
                Err(AppError::TooManyRequests { retry_after_secs })
            }
        }
    }
}

/// The Redis store failed. The caller answers 503 and lets no attempt through.
#[derive(Debug, thiserror::Error)]
#[error("rate limit store unavailable")]
pub struct RateLimitUnavailable(#[source] redis::RedisError);

impl RateLimitUnavailable {
    /// Wraps the store error. A test double uses it to simulate a Redis outage.
    pub fn new(source: redis::RedisError) -> Self {
        Self(source)
    }
}

impl From<RateLimitUnavailable> for AppError {
    fn from(error: RateLimitUnavailable) -> Self {
        tracing::warn!(error = ?error, "rate limit store unavailable");
        AppError::ServiceUnavailable
    }
}

/// Counts one attempt of `id` in `scope` and says whether it is over `limit` for `window`.
pub async fn hit(
    conn: &mut impl ConnectionLike,
    scope: &str,
    id: &str,
    limit: u32,
    window: Duration,
) -> Result<RateLimit, RateLimitUnavailable> {
    let key = format!("{KEY_PREFIX}:{scope}:{id}");
    let window_secs = window.as_secs().max(1);
    // One atomic pipeline: count, set the expiry on the first hit only (NX), read what is left.
    let (count, _expiry_set, ttl): (i64, i64, i64) = redis::pipe()
        .atomic()
        .cmd("INCR")
        .arg(&key)
        .cmd("EXPIRE")
        .arg(&key)
        .arg(window_secs)
        .arg("NX")
        .cmd("TTL")
        .arg(&key)
        .query_async(conn)
        .await
        .map_err(RateLimitUnavailable)?;
    if count > i64::from(limit) {
        let retry_after_secs = u64::try_from(ttl).unwrap_or(1).max(1);
        return Ok(RateLimit::Blocked { retry_after_secs });
    }
    Ok(RateLimit::Allowed)
}

/// A counter store the services use, so a test can replace Redis (for example with one that fails).
pub trait RateLimitStore: Send + Sync {
    fn hit<'a>(
        &'a self,
        scope: &'a str,
        id: &'a str,
        limit: u32,
        window: Duration,
    ) -> Pin<Box<dyn Future<Output = Result<RateLimit, RateLimitUnavailable>> + Send + 'a>>;

    /// Deletes the counter of `id` in `scope`, so its window starts again (a good login, a reset).
    fn reset<'a>(
        &'a self,
        scope: &'a str,
        id: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<(), RateLimitUnavailable>> + Send + 'a>>;
}

/// The store used in production: the queue Redis.
#[derive(Clone)]
pub struct RedisRateLimitStore(ConnectionManager);

impl RedisRateLimitStore {
    pub fn new(redis: ConnectionManager) -> Self {
        Self(redis)
    }
}

impl RateLimitStore for RedisRateLimitStore {
    fn hit<'a>(
        &'a self,
        scope: &'a str,
        id: &'a str,
        limit: u32,
        window: Duration,
    ) -> Pin<Box<dyn Future<Output = Result<RateLimit, RateLimitUnavailable>> + Send + 'a>> {
        Box::pin(async move {
            let mut conn = self.0.clone();
            hit(&mut conn, scope, id, limit, window).await
        })
    }

    fn reset<'a>(
        &'a self,
        scope: &'a str,
        id: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<(), RateLimitUnavailable>> + Send + 'a>> {
        Box::pin(async move {
            let mut conn = self.0.clone();
            let _deleted: i64 = redis::cmd("DEL")
                .arg(format!("{KEY_PREFIX}:{scope}:{id}"))
                .query_async(&mut conn)
                .await
                .map_err(RateLimitUnavailable)?;
            Ok(())
        })
    }
}

/// The key of a client address: IPv4 as it is, IPv6 as its /64 prefix, so one machine cannot
/// spread attempts over its whole /64 block. An IPv4-mapped IPv6 address counts as IPv4.
pub fn ip_bucket(ip: IpAddr) -> String {
    match ip.to_canonical() {
        IpAddr::V4(v4) => v4.to_string(),
        IpAddr::V6(v6) => {
            let [a, b, c, d, ..] = v6.segments();
            format!("{a:x}:{b:x}:{c:x}:{d:x}::/64")
        }
    }
}

/// Counter stores for service tests: no Redis, so tests share no counter.
#[cfg(any(test, feature = "test-support"))]
#[allow(
    clippy::unwrap_used,
    reason = "test double: a poisoned lock must stop the test"
)]
pub mod fakes {
    use std::{collections::HashMap, future::Future, pin::Pin, sync::Mutex, time::Duration};

    use super::{RateLimit, RateLimitStore, RateLimitUnavailable};

    /// In-memory counters with the same rule as the Redis store: over `limit` is blocked for the
    /// whole window. No time passes in a test, so the window never ends.
    #[derive(Default)]
    pub struct FakeStore(Mutex<HashMap<(String, String), u32>>);

    impl RateLimitStore for FakeStore {
        fn hit<'a>(
            &'a self,
            scope: &'a str,
            id: &'a str,
            limit: u32,
            window: Duration,
        ) -> Pin<Box<dyn Future<Output = Result<RateLimit, RateLimitUnavailable>> + Send + 'a>>
        {
            Box::pin(async move {
                let mut counters = self.0.lock().unwrap();
                let count = counters
                    .entry((scope.to_owned(), id.to_owned()))
                    .or_insert(0);
                *count += 1;
                if *count > limit {
                    Ok(RateLimit::Blocked {
                        retry_after_secs: window.as_secs(),
                    })
                } else {
                    Ok(RateLimit::Allowed)
                }
            })
        }

        fn reset<'a>(
            &'a self,
            scope: &'a str,
            id: &'a str,
        ) -> Pin<Box<dyn Future<Output = Result<(), RateLimitUnavailable>> + Send + 'a>> {
            Box::pin(async move {
                self.0
                    .lock()
                    .unwrap()
                    .remove(&(scope.to_owned(), id.to_owned()));
                Ok(())
            })
        }
    }

    /// A store that is down. A limited route must fail closed with it (plan N5).
    pub struct BrokenStore;

    impl RateLimitStore for BrokenStore {
        fn hit<'a>(
            &'a self,
            _scope: &'a str,
            _id: &'a str,
            _limit: u32,
            _window: Duration,
        ) -> Pin<Box<dyn Future<Output = Result<RateLimit, RateLimitUnavailable>> + Send + 'a>>
        {
            Box::pin(async {
                Err(RateLimitUnavailable::new(redis::RedisError::from((
                    redis::ErrorKind::Io,
                    "down",
                ))))
            })
        }

        fn reset<'a>(
            &'a self,
            _scope: &'a str,
            _id: &'a str,
        ) -> Pin<Box<dyn Future<Output = Result<(), RateLimitUnavailable>> + Send + 'a>> {
            Box::pin(async {
                Err(RateLimitUnavailable::new(redis::RedisError::from((
                    redis::ErrorKind::Io,
                    "down",
                ))))
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{net::IpAddr, time::Duration};

    use redis::{Cmd, RedisFuture, Value, aio::ConnectionLike};
    use uuid::Uuid;

    use super::{RateLimit, hit, ip_bucket};
    use crate::test_support::redis_url;

    async fn redis() -> redis::aio::ConnectionManager {
        apalis_redis::connect(redis_url()).await.unwrap()
    }

    /// A scope no other test uses, so parallel tests share no counter.
    fn scope() -> String {
        format!("test-{}", Uuid::now_v7())
    }

    const WINDOW: Duration = Duration::from_secs(60);

    #[tokio::test]
    async fn the_attempt_over_the_limit_is_blocked() {
        let mut conn = redis().await;
        let scope = scope();

        for _ in 0..20 {
            assert_eq!(
                hit(&mut conn, &scope, "ip-a", 20, WINDOW).await.unwrap(),
                RateLimit::Allowed
            );
        }
        let blocked = hit(&mut conn, &scope, "ip-a", 20, WINDOW).await.unwrap();

        assert!(
            matches!(blocked, RateLimit::Blocked { retry_after_secs } if (1..=60).contains(&retry_after_secs)),
            "{blocked:?}"
        );
    }

    #[tokio::test]
    async fn ids_have_separate_counters() {
        let mut conn = redis().await;
        let scope = scope();
        hit(&mut conn, &scope, "ip-a", 1, WINDOW).await.unwrap();
        let second_a = hit(&mut conn, &scope, "ip-a", 1, WINDOW).await.unwrap();
        let first_b = hit(&mut conn, &scope, "ip-b", 1, WINDOW).await.unwrap();

        assert!(matches!(second_a, RateLimit::Blocked { .. }));
        assert_eq!(first_b, RateLimit::Allowed);
    }

    #[tokio::test]
    async fn the_window_ends_and_the_counter_resets() {
        let mut conn = redis().await;
        let scope = scope();
        let window = Duration::from_secs(1);
        hit(&mut conn, &scope, "ip-a", 1, window).await.unwrap();
        assert!(matches!(
            hit(&mut conn, &scope, "ip-a", 1, window).await.unwrap(),
            RateLimit::Blocked { .. }
        ));

        tokio::time::sleep(Duration::from_millis(1_200)).await;

        assert_eq!(
            hit(&mut conn, &scope, "ip-a", 1, window).await.unwrap(),
            RateLimit::Allowed
        );
    }

    #[tokio::test]
    async fn the_counter_always_has_an_expiry() {
        let mut conn = redis().await;
        let scope = scope();
        hit(&mut conn, &scope, "ip-a", 5, WINDOW).await.unwrap();
        hit(&mut conn, &scope, "ip-a", 5, WINDOW).await.unwrap();

        let keys: Vec<String> = redis::cmd("KEYS")
            .arg(format!("aksara:rl:{scope}:*"))
            .query_async(&mut conn)
            .await
            .unwrap();
        let ttl: i64 = redis::cmd("TTL")
            .arg(&keys[0])
            .query_async(&mut conn)
            .await
            .unwrap();

        assert_eq!(keys.len(), 1);
        assert!((1..=60).contains(&ttl), "ttl {ttl}");
    }

    /// A connection that fails every command, like a Redis outage.
    struct Broken;

    impl ConnectionLike for Broken {
        fn req_packed_command<'a>(&'a mut self, _cmd: &'a Cmd) -> RedisFuture<'a, Value> {
            Box::pin(async { Err(redis::RedisError::from((redis::ErrorKind::Io, "down"))) })
        }

        fn req_packed_commands<'a>(
            &'a mut self,
            _pipeline: &'a redis::Pipeline,
            _offset: usize,
            _count: usize,
        ) -> RedisFuture<'a, Vec<Value>> {
            Box::pin(async { Err(redis::RedisError::from((redis::ErrorKind::Io, "down"))) })
        }

        fn get_db(&self) -> i64 {
            0
        }
    }

    #[tokio::test]
    async fn a_redis_failure_is_an_error_and_never_allows_the_attempt() {
        let result = hit(&mut Broken, "login-ip", "ip-a", 20, WINDOW).await;

        assert!(result.is_err());
    }

    #[test]
    fn ipv4_is_its_own_bucket() {
        assert_eq!(ip_bucket("203.0.113.7".parse().unwrap()), "203.0.113.7");
    }

    #[test]
    fn ipv6_addresses_in_one_64_share_a_bucket() {
        let a: IpAddr = "2001:db8:1:2:aaaa:bbbb:cccc:dddd".parse().unwrap();
        let b: IpAddr = "2001:db8:1:2:1:2:3:4".parse().unwrap();
        let other: IpAddr = "2001:db8:1:3::1".parse().unwrap();

        assert_eq!(ip_bucket(a), ip_bucket(b));
        assert_ne!(ip_bucket(a), ip_bucket(other));
    }

    #[test]
    fn an_ipv4_mapped_ipv6_address_is_the_ipv4_bucket() {
        let mapped: IpAddr = "::ffff:203.0.113.7".parse().unwrap();

        assert_eq!(ip_bucket(mapped), "203.0.113.7");
    }
}
