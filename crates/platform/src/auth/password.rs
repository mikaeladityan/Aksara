//! Password hashing: Argon2id with the OWASP minimum parameters (BR2, S25, C01).

use argon2::{
    Algorithm, Argon2, Params, Version,
    password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash},
};
use secrecy::{ExposeSecret, SecretString};

/// Memory in KiB (19 MiB), iterations, and lanes: the OWASP Password Storage minimum.
const MEMORY_KIB: u32 = 19_456;
const ITERATIONS: u32 = 2;
const LANES: u32 = 1;
/// Argon2 computations that may run at once in this process. Each takes 19 MiB, so an unbounded
/// count lets many source addresses exhaust memory (S22). A request that waits is bounded by the
/// 30 s request timeout.
const HASH_CONCURRENCY: usize = 8;

/// Hashing failed. Typed so no module error wraps `anyhow` (E05); the text names no value.
#[derive(Debug, thiserror::Error)]
pub enum PasswordError {
    /// The caller answers with a field error, never with a 500.
    #[error("the password is too common")]
    TooCommon,
    #[error("password hashing failed")]
    Hash,
    #[error("password hashing task failed")]
    Task,
    #[error("no password hashing slot available")]
    Slots,
}

/// One process-wide queue for every hash and verify. A static is fine here: it holds no request
/// or user data (FA07 does not apply to the API crate).
static PERMITS: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(HASH_CONCURRENCY);

/// Waits for a free computation slot. The semaphore is never closed, so this cannot fail.
async fn acquire() -> Result<tokio::sync::SemaphorePermit<'static>, PasswordError> {
    PERMITS.acquire().await.map_err(|_| PasswordError::Slots)
}

fn argon2() -> Result<Argon2<'static>, PasswordError> {
    let params =
        Params::new(MEMORY_KIB, ITERATIONS, LANES, None).map_err(|_| PasswordError::Hash)?;
    Ok(Argon2::new(Algorithm::Argon2id, Version::V0x13, params))
}

/// Hashes a password that a person chose or set for somebody (BR32). `personal` holds the email and the
/// name of the `Account`. Every path that stores a new password calls this, never `hash`.
///
/// Errors: `TooCommon`, before any Argon2 work.
pub async fn hash_new(password: SecretString, personal: &[&str]) -> Result<String, PasswordError> {
    if super::common::is_common(password.expose_secret(), personal) {
        return Err(PasswordError::TooCommon);
    }
    hash(password).await
}

/// Hashes a password with a random salt, without the check of `hash_new`: for the rehash at sign-in. Runs in `spawn_blocking` (C01).
pub async fn hash(password: SecretString) -> Result<String, PasswordError> {
    let permit = acquire().await?;
    #[cfg(any(test, feature = "test-support"))]
    let counter = probe::HASH_COUNTER.try_with(Clone::clone).ok();
    tokio::task::spawn_blocking(move || {
        // Held by the computation, not by the request: a cancelled request frees no slot early.
        let _permit = permit;
        #[cfg(any(test, feature = "test-support"))]
        let _active = probe::track();
        #[cfg(any(test, feature = "test-support"))]
        if let Some(counter) = counter {
            counter.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        }
        let phc = argon2()?
            .hash_password(password.expose_secret().as_bytes())
            .map_err(|_| PasswordError::Hash)?;
        Ok(phc.to_string())
    })
    .await
    .map_err(|_| PasswordError::Task)?
}

/// True when `password` matches the PHC string `phc`. A malformed `phc` is a mismatch.
/// Runs in `spawn_blocking` (C01).
pub async fn verify(password: SecretString, phc: String) -> bool {
    run_verify(password, phc).await
}

/// One verify against a fixed hash, result ignored. Every login failure that has no usable hash
/// (unknown, locked, or suspended `Account`) calls it, so all failure paths cost one Argon2id
/// verify (BR3).
pub async fn verify_dummy(password: SecretString) {
    run_verify(password, DUMMY_PHC.to_owned()).await;
}

async fn run_verify(password: SecretString, phc: String) -> bool {
    // A failed `acquire` cannot happen (the semaphore stays open); treat it as a mismatch.
    let Ok(permit) = acquire().await else {
        return false;
    };
    #[cfg(any(test, feature = "test-support"))]
    probe::pause_point().await;
    #[cfg(any(test, feature = "test-support"))]
    let counter = probe::VERIFY_COUNTER.try_with(Clone::clone).ok();
    tokio::task::spawn_blocking(move || {
        // Held by the computation, not by the request: a cancelled request frees no slot early.
        let _permit = permit;
        #[cfg(any(test, feature = "test-support"))]
        let _active = probe::track();
        #[cfg(any(test, feature = "test-support"))]
        if let Some(counter) = counter {
            counter.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        }
        let Ok(parsed) = PasswordHash::new(&phc) else {
            return false;
        };
        let Ok(hasher) = argon2() else {
            return false;
        };
        hasher
            .verify_password(password.expose_secret().as_bytes(), &parsed)
            .is_ok()
    })
    .await
    .unwrap_or(false)
}

/// True when `phc` was made with weaker parameters than the current ones, or is not Argon2id.
/// The login replaces such a hash after a successful verify (BR2).
pub fn needs_rehash(phc: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(phc) else {
        return true;
    };
    if parsed.algorithm.as_str() != "argon2id" {
        return true;
    }
    match Params::try_from(&parsed) {
        Ok(params) => {
            params.m_cost() < MEMORY_KIB || params.t_cost() < ITERATIONS || params.p_cost() < LANES
        }
        Err(_) => true,
    }
}

/// A valid Argon2id hash with the current parameters, made for the string "dummy". It is only
/// ever verified against.
const DUMMY_PHC: &str = "$argon2id$v=19$m=19456,t=2,p=1$dKO4nu078z3CLV9EV10/Pw$h3XxwWfhwkx1W4xI38nizvY4MLBacocCrZaE0ruC5MY";

#[cfg(any(test, feature = "test-support"))]
pub mod probe {
    //! Test hooks: they count and pause the Argon2 work of one test task.

    use std::sync::{Arc, atomic::AtomicUsize};

    tokio::task_local! {
        /// Counts Argon2 verifications made inside `VERIFY_COUNTER.scope(..)`. Test only: it
        /// lets a service test prove that every login failure path runs one verify (BR3).
        pub static VERIFY_COUNTER: Arc<AtomicUsize>;
        /// Counts Argon2 hash computations made inside `HASH_COUNTER.scope(..)`. Test only: it
        /// lets a service test prove that a path costs one hash for every kind of email (AB1).
        pub static HASH_COUNTER: Arc<AtomicUsize>;
        /// Holds each verify made inside `VERIFY_PAUSE.scope(..)` until the test resumes it. Test
        /// only: it lets a service test look at the database while a verify runs.
        pub static VERIFY_PAUSE: Arc<VerifyPause>;
    }

    #[derive(Default)]
    pub struct VerifyPause {
        pub started: tokio::sync::Notify,
        pub resume: tokio::sync::Notify,
    }

    pub(super) async fn pause_point() {
        if let Ok(pause) = VERIFY_PAUSE.try_with(Arc::clone) {
            pause.started.notify_one();
            pause.resume.notified().await;
        }
    }

    /// Peak number of Argon2 computations that ran at the same time in this test process.
    static ACTIVE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    pub static PEAK: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

    /// Held while one Argon2 computation runs; records the peak (S22).
    pub struct ActiveGuard;

    pub fn track() -> ActiveGuard {
        use std::sync::atomic::Ordering::SeqCst;
        let now = ACTIVE.fetch_add(1, SeqCst) + 1;
        PEAK.fetch_max(now, SeqCst);
        ActiveGuard
    }

    impl Drop for ActiveGuard {
        fn drop(&mut self) {
            ACTIVE.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, atomic::AtomicUsize};

    use secrecy::SecretString;

    use super::{
        DUMMY_PHC, PasswordError, hash, hash_new, needs_rehash,
        probe::{HASH_COUNTER, PEAK, VERIFY_COUNTER},
        verify, verify_dummy,
    };

    fn secret(text: &str) -> SecretString {
        SecretString::from(text.to_owned())
    }

    #[tokio::test]
    async fn hash_is_argon2id_with_the_current_parameters() {
        let phc = hash(secret("correct horse battery staple")).await.unwrap();

        assert!(phc.starts_with("$argon2id$v=19$m=19456,t=2,p=1$"), "{phc}");
        assert!(!needs_rehash(&phc));
    }

    #[tokio::test]
    async fn a_common_new_password_is_refused_before_any_hash_runs() {
        let counter = Arc::new(AtomicUsize::new(0));

        let refused = HASH_COUNTER
            .scope(counter.clone(), hash_new(secret("Password1234"), &[]))
            .await;
        let accepted = hash_new(secret("correct horse battery staple"), &["a@example.com"]).await;

        assert!(matches!(refused, Err(PasswordError::TooCommon)));
        assert_eq!(counter.load(std::sync::atomic::Ordering::SeqCst), 0);
        assert!(accepted.is_ok());
    }

    #[tokio::test]
    async fn two_hashes_of_one_password_differ() {
        let a = hash(secret("same password")).await.unwrap();
        let b = hash(secret("same password")).await.unwrap();

        assert_ne!(a, b);
    }

    #[tokio::test]
    async fn verify_accepts_the_right_password_and_rejects_a_wrong_one() {
        let phc = hash(secret("right password")).await.unwrap();

        assert!(verify(secret("right password"), phc.clone()).await);
        assert!(!verify(secret("wrong password"), phc).await);
    }

    #[tokio::test]
    async fn verify_rejects_a_malformed_hash() {
        for phc in ["", "not a hash", "$argon2id$v=19$m=19456,t=2,p=1$x$y"] {
            assert!(!verify(secret("anything"), phc.to_owned()).await, "{phc}");
        }
    }

    #[test]
    fn weaker_or_foreign_hashes_need_a_rehash() {
        assert!(needs_rehash(
            "$argon2id$v=19$m=4096,t=1,p=1$c29tZXNhbHQ$aGFzaGhhc2hoYXNoaGFzaGhhc2hoYXNoaGFzaGhhc2g"
        ));
        assert!(needs_rehash(
            "$argon2i$v=19$m=19456,t=2,p=1$c29tZXNhbHQ$aGFzaGhhc2hoYXNoaGFzaGhhc2hoYXNoaGFzaGhhc2g"
        ));
        assert!(needs_rehash("not a hash"));
        assert!(needs_rehash(""));
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn many_parallel_computations_never_exceed_the_global_limit() {
        // S22: without a cap, 40 requests start 40 computations of 19 MiB at once.
        let phc = hash(secret("right password")).await.unwrap();
        PEAK.store(0, std::sync::atomic::Ordering::SeqCst);

        let results = futures::future::join_all(
            (0..40).map(|_| verify(secret("wrong password"), phc.clone())),
        )
        .await;

        assert!(results.iter().all(|ok| !ok));
        let peak = PEAK.load(std::sync::atomic::Ordering::SeqCst);
        assert!(peak <= super::HASH_CONCURRENCY, "peak {peak}");
        assert!(
            peak >= 2,
            "the cap must still allow parallel work, peak {peak}"
        );
    }

    /// A request that ends early (timeout, closed connection) drops its future, but the blocking
    /// computation goes on. Its slot must stay taken until the computation ends (S22).
    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn cancelled_computations_keep_their_slot_until_they_end() {
        let phc = hash(secret("right password")).await.unwrap();
        PEAK.store(0, std::sync::atomic::Ordering::SeqCst);

        for _ in 0..12 {
            let _ = tokio::time::timeout(
                std::time::Duration::from_millis(5),
                futures::future::join_all(
                    (0..super::HASH_CONCURRENCY)
                        .map(|_| verify(secret("wrong password"), phc.clone())),
                ),
            )
            .await;
        }

        let peak = PEAK.load(std::sync::atomic::Ordering::SeqCst);
        assert!(peak <= super::HASH_CONCURRENCY, "peak {peak}");
    }

    #[test]
    fn dummy_hash_has_the_current_parameters() {
        assert!(
            !needs_rehash(DUMMY_PHC),
            "regenerate DUMMY_PHC after a parameter change"
        );
    }

    #[tokio::test]
    async fn dummy_verify_runs_one_argon2_verification() {
        let counter = Arc::new(AtomicUsize::new(0));

        VERIFY_COUNTER
            .scope(counter.clone(), async {
                verify_dummy(secret("anything")).await;
            })
            .await;

        assert_eq!(counter.load(std::sync::atomic::Ordering::SeqCst), 1);
    }
}
