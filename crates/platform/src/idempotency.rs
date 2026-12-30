//! `Idempotency-Key` storage for POSTs that move money or stock, create a financial document,
//! or cause an external side effect (S11).
//!
//! The service claims the key and does the effect in one transaction:
//! `request_hash` → `begin` → `claim` → effect + audit → `complete` → `commit`.
//! A second request with the same key waits on the first transaction's row lock, then replays
//! its stored response; after 1 s it gets `InProgress`. A rollback frees the key.

use serde::Serialize;
use sha2::{Digest, Sha256};
use sqlx::{PgPool, postgres::PgTransaction};
use uuid::Uuid;

/// SQLSTATE `lock_not_available`: the `lock_timeout` below expired.
const LOCK_NOT_AVAILABLE: &str = "55P03";

#[derive(Debug, Clone, Copy, PartialEq, Eq, sqlx::Type)]
#[sqlx(type_name = "idempotency_status", rename_all = "snake_case")]
pub enum IdempotencyStatus {
    InProgress,
    Completed,
}

/// Who used the key. The table's primary key is `(actor_id, key)`, so one key of two actors is two
/// claims.
#[derive(Debug, Clone, Copy)]
pub struct Scope {
    pub actor_id: Uuid,
    pub key: Uuid,
}

/// The answer of an S11 request: stored with the effect, and returned again on a replay.
#[derive(Debug, Clone, PartialEq)]
pub struct Response {
    pub status: u16,
    pub body: serde_json::Value,
}

#[derive(Debug)]
pub enum Claim {
    /// First use of the key: do the effect, then call `complete` in the same transaction.
    New,
    /// The key completed before with the same operation and body: return this response.
    Replay {
        status: u16,
        body: serde_json::Value,
    },
    /// The key was used with another operation or body → 422 `idempotency_key_reused`.
    Reused,
    /// Another request with this key has not finished → 409 `idempotency_in_progress`.
    InProgress,
}

/// SHA-256 of `operation`, a zero byte, and the JSON of the validated request.
/// `operation` is the audit action string (`"<module>.<verb>"`), so the same key and body on
/// another operation never replays this one's response (N11). The JSON field order is the
/// struct's field order, so equal requests hash equally.
pub fn request_hash<T: Serialize>(
    operation: &'static str,
    request: &T,
) -> serde_json::Result<Vec<u8>> {
    let body = serde_json::to_vec(request)?;
    let mut hasher = Sha256::new();
    hasher.update(operation.as_bytes());
    hasher.update([0]);
    hasher.update(&body);
    Ok(hasher.finalize().to_vec())
}

/// Claims the key inside the caller's transaction. The type requires a transaction: outside
/// one, the claim would commit on its own and the effect could run twice.
pub async fn claim(
    tx: &mut PgTransaction<'_>,
    scope: &Scope,
    request_hash: &[u8],
) -> sqlx::Result<Claim> {
    // A second request blocks on the primary key until the first commits or rolls back. Keep
    // the wait short: each waiter holds a pool connection, so a long wait lets parallel
    // duplicates drain the pool. After 1 s the waiter gets 409 and the client retries.
    // The short timeout covers the claim only; the effect after it keeps the session value.
    let previous = sqlx::query_scalar!(r#"SELECT current_setting('lock_timeout') AS "value!""#)
        .fetch_one(&mut **tx)
        .await?;
    sqlx::query!("SET LOCAL lock_timeout = '1s'")
        .execute(&mut **tx)
        .await?;

    let inserted = sqlx::query_scalar!(
        r#"INSERT INTO idempotency_keys (actor_id, key, request_hash)
           VALUES ($1, $2, $3)
           ON CONFLICT (actor_id, key) DO NOTHING
           RETURNING key"#,
        scope.actor_id,
        scope.key,
        request_hash,
    )
    .fetch_optional(&mut **tx)
    .await;
    let inserted = match inserted {
        Ok(inserted) => inserted,
        // The failed statement aborted the transaction; the caller rolls it back.
        Err(err) if is_lock_timeout(&err) => return Ok(Claim::InProgress),
        Err(err) => return Err(err),
    };
    sqlx::query_scalar!(
        r#"SELECT set_config('lock_timeout', $1, true) AS "value!""#,
        previous
    )
    .fetch_one(&mut **tx)
    .await?;
    if inserted.is_some() {
        return Ok(Claim::New);
    }

    let row = sqlx::query!(
        r#"SELECT request_hash, status AS "status: IdempotencyStatus", response_status, response_body
           FROM idempotency_keys
           WHERE actor_id = $1 AND key = $2"#,
        scope.actor_id,
        scope.key,
    )
    .fetch_one(&mut **tx)
    .await?;

    if row.request_hash != request_hash {
        return Ok(Claim::Reused);
    }
    Ok(match (row.status, row.response_status, row.response_body) {
        (IdempotencyStatus::Completed, Some(status), Some(body)) => match u16::try_from(status) {
            Ok(status) => Claim::Replay { status, body },
            Err(_) => Claim::InProgress,
        },
        _ => Claim::InProgress,
    })
}

/// Whether a row of `scope` exists, read once without a lock before the transaction. A caller
/// uses it to skip work that a replay must not repeat, for example a rate limit count; the claim
/// in the transaction stays the authority.
pub async fn is_known(db: &PgPool, scope: &Scope) -> sqlx::Result<bool> {
    sqlx::query_scalar!(
        r#"SELECT EXISTS (
               SELECT 1 FROM idempotency_keys WHERE actor_id = $1 AND key = $2
           ) AS "exists!""#,
        scope.actor_id,
        scope.key,
    )
    .fetch_one(db)
    .await
}

/// Stores the response in the same transaction as the effect.
/// Errors with `RowNotFound` when this transaction holds no open claim for the key: without
/// the stored response, a retry would run the effect again. A completed key is final; its
/// stored response is never overwritten.
pub async fn complete(
    tx: &mut PgTransaction<'_>,
    scope: &Scope,
    response_status: u16,
    response_body: &serde_json::Value,
) -> sqlx::Result<()> {
    let status =
        i16::try_from(response_status).map_err(|err| sqlx::Error::Encode(Box::new(err)))?;
    let updated = sqlx::query!(
        r#"UPDATE idempotency_keys
           SET status = 'completed', response_status = $3, response_body = $4, updated_at = now()
           WHERE actor_id = $1 AND key = $2 AND status = 'in_progress'"#,
        scope.actor_id,
        scope.key,
        status,
        response_body,
    )
    .execute(&mut **tx)
    .await?;
    if updated.rows_affected() != 1 {
        return Err(sqlx::Error::RowNotFound);
    }
    Ok(())
}

fn is_lock_timeout(err: &sqlx::Error) -> bool {
    err.as_database_error()
        .and_then(|db| db.code())
        .is_some_and(|code| code == LOCK_NOT_AVAILABLE)
}

/// Rows deleted per statement, so one purge never holds a long lock.
const PURGE_BATCH: i64 = 1_000;

/// Deletes keys older than 24 h in batches until a batch comes back short. Safe to repeat (J03).
pub async fn purge_expired(db: &PgPool) -> sqlx::Result<u64> {
    let mut total = 0;
    loop {
        let deleted = sqlx::query!(
            r#"DELETE FROM idempotency_keys
               WHERE (actor_id, key) IN (
                   SELECT actor_id, key FROM idempotency_keys
                   WHERE created_at < now() - interval '24 hours'
                   LIMIT $1
               )"#,
            PURGE_BATCH,
        )
        .execute(db)
        .await?
        .rows_affected();
        total += deleted;
        if deleted < PURGE_BATCH.unsigned_abs() {
            return Ok(total);
        }
    }
}

#[cfg(test)]
mod tests {
    use sqlx::PgPool;
    use uuid::Uuid;

    use super::{Claim, Scope, claim, complete, purge_expired, request_hash};

    async fn insert_key(pool: &PgPool, age: &str) -> Uuid {
        let key = Uuid::now_v7();
        sqlx::query(
            "INSERT INTO idempotency_keys (actor_id, key, request_hash, created_at)
             VALUES ($1, $2, $3, now() - $4::interval)",
        )
        .bind(Uuid::now_v7())
        .bind(key)
        .bind(vec![0_u8; 32])
        .bind(age)
        .execute(pool)
        .await
        .unwrap();
        key
    }

    async fn exists(pool: &PgPool, key: Uuid) -> bool {
        sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS (SELECT 1 FROM idempotency_keys WHERE key = $1)",
        )
        .bind(key)
        .fetch_one(pool)
        .await
        .unwrap()
    }

    #[sqlx::test(migrations = "../../apps/core-api/migrations")]
    async fn purge_deletes_keys_older_than_24_hours_only(pool: PgPool) {
        let old = insert_key(&pool, "25 hours").await;
        let fresh = insert_key(&pool, "1 hour").await;

        let deleted = purge_expired(&pool).await.unwrap();

        assert_eq!(deleted, 1);
        assert!(!exists(&pool, old).await);
        assert!(exists(&pool, fresh).await);
    }

    #[test]
    fn request_hash_depends_on_operation_and_body() {
        let body = serde_json::json!({ "amount": 100 });
        let other = serde_json::json!({ "amount": 101 });

        let a = request_hash("payments.record", &body).unwrap();

        assert_eq!(a.len(), 32);
        assert_eq!(a, request_hash("payments.record", &body).unwrap());
        assert_ne!(a, request_hash("refunds.record", &body).unwrap());
        assert_ne!(a, request_hash("payments.record", &other).unwrap());
    }

    /// A rolled-back effect frees the key: the retry is a new claim, not a replay.
    #[sqlx::test(migrations = "../../apps/core-api/migrations")]
    async fn rollback_frees_the_key(pool: PgPool) {
        let scope = Scope {
            actor_id: Uuid::now_v7(),
            key: Uuid::now_v7(),
        };
        let hash = request_hash("payments.record", &1).unwrap();

        let mut tx = pool.begin().await.unwrap();
        assert!(matches!(
            claim(&mut tx, &scope, &hash).await.unwrap(),
            Claim::New
        ));
        tx.rollback().await.unwrap();

        let mut tx = pool.begin().await.unwrap();
        assert!(matches!(
            claim(&mut tx, &scope, &hash).await.unwrap(),
            Claim::New
        ));
        complete(&mut tx, &scope, 201, &serde_json::json!({ "ok": true }))
            .await
            .unwrap();
        tx.commit().await.unwrap();

        let mut tx = pool.begin().await.unwrap();
        assert!(matches!(
            claim(&mut tx, &scope, &hash).await.unwrap(),
            Claim::Replay { status: 201, .. }
        ));
    }

    /// The key belongs to one actor: another actor with the same key gets its own claim.
    #[sqlx::test(migrations = "../../apps/core-api/migrations")]
    async fn keys_are_scoped_per_actor(pool: PgPool) {
        let key = Uuid::now_v7();
        let hash = request_hash("payments.record", &1).unwrap();
        for _ in 0..2 {
            let scope = Scope {
                actor_id: Uuid::now_v7(),
                key,
            };
            let mut tx = pool.begin().await.unwrap();
            assert!(matches!(
                claim(&mut tx, &scope, &hash).await.unwrap(),
                Claim::New
            ));
            complete(&mut tx, &scope, 201, &serde_json::json!({}))
                .await
                .unwrap();
            tx.commit().await.unwrap();
        }
    }

    /// A waiter gives up after the 1 s lock timeout with `InProgress`, so duplicates cannot
    /// hold pool connections for long.
    #[sqlx::test(migrations = "../../apps/core-api/migrations")]
    async fn a_second_claim_gives_up_quickly_while_the_first_runs(pool: PgPool) {
        let scope = Scope {
            actor_id: Uuid::now_v7(),
            key: Uuid::now_v7(),
        };
        let hash = request_hash("payments.record", &1).unwrap();
        let mut first = pool.begin().await.unwrap();
        assert!(matches!(
            claim(&mut first, &scope, &hash).await.unwrap(),
            Claim::New
        ));

        let started = std::time::Instant::now();
        let mut second = pool.begin().await.unwrap();
        let outcome = claim(&mut second, &scope, &hash).await.unwrap();

        assert!(matches!(outcome, Claim::InProgress));
        assert!(
            started.elapsed() < std::time::Duration::from_secs(2),
            "waited {:?}",
            started.elapsed()
        );
    }

    /// `complete` without a claim in the same transaction is a coding error, not a silent no-op.
    #[sqlx::test(migrations = "../../apps/core-api/migrations")]
    async fn complete_without_claim_fails(pool: PgPool) {
        let scope = Scope {
            actor_id: Uuid::now_v7(),
            key: Uuid::now_v7(),
        };
        let mut tx = pool.begin().await.unwrap();

        let result = complete(&mut tx, &scope, 201, &serde_json::json!({})).await;

        assert!(result.is_err());
    }

    /// The 1 s lock timeout covers only the claim. The effect and the audit that follow in
    /// the same transaction keep the session's own `lock_timeout` (D14 row locks may wait).
    #[sqlx::test(migrations = "../../apps/core-api/migrations")]
    async fn claim_restores_the_lock_timeout_for_the_rest_of_the_transaction(pool: PgPool) {
        let scope = Scope {
            actor_id: Uuid::now_v7(),
            key: Uuid::now_v7(),
        };
        let hash = request_hash("payments.record", &1).unwrap();
        let mut tx = pool.begin().await.unwrap();
        let before: String = sqlx::query_scalar("SHOW lock_timeout")
            .fetch_one(&mut *tx)
            .await
            .unwrap();

        assert!(matches!(
            claim(&mut tx, &scope, &hash).await.unwrap(),
            Claim::New
        ));

        let after: String = sqlx::query_scalar("SHOW lock_timeout")
            .fetch_one(&mut *tx)
            .await
            .unwrap();
        assert_eq!(after, before);
    }

    /// A completed key is final: a later `complete` fails and the stored response stays.
    #[sqlx::test(migrations = "../../apps/core-api/migrations")]
    async fn complete_cannot_overwrite_a_completed_key(pool: PgPool) {
        let scope = Scope {
            actor_id: Uuid::now_v7(),
            key: Uuid::now_v7(),
        };
        let hash = request_hash("payments.record", &1).unwrap();
        let mut tx = pool.begin().await.unwrap();
        assert!(matches!(
            claim(&mut tx, &scope, &hash).await.unwrap(),
            Claim::New
        ));
        complete(&mut tx, &scope, 201, &serde_json::json!({ "first": true }))
            .await
            .unwrap();
        tx.commit().await.unwrap();

        let mut tx = pool.begin().await.unwrap();
        let second = complete(&mut tx, &scope, 200, &serde_json::json!({ "first": false })).await;
        tx.commit().await.unwrap();

        assert!(second.is_err());
        let mut tx = pool.begin().await.unwrap();
        assert!(matches!(
            claim(&mut tx, &scope, &hash).await.unwrap(),
            Claim::Replay { status: 201, body } if body == serde_json::json!({ "first": true })
        ));
    }
}
