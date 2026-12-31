//! The daily deletes of the Portal sign-in tables (docs/modules/portal-auth/data.md, D11). Every
//! time comparison uses the database clock.

use sqlx::PgPool;

/// Open registrations 7 days after their last request (BR24), ended resets, mail slots after 1 day,
/// mail claims after 30 days, and sessions `session_days` days after their end. Returns the count.
pub(in crate::modules::portal::auth) async fn purge_expired(
    db: &PgPool,
    session_days: i32,
) -> sqlx::Result<u64> {
    let registrations = sqlx::query!(
        "DELETE FROM portal_registrations WHERE requested_at < now() - interval '7 days'"
    )
    .execute(db)
    .await?;
    let resets = sqlx::query!("DELETE FROM portal_password_resets WHERE expires_at <= now()")
        .execute(db)
        .await?;
    let slots = sqlx::query!(
        "DELETE FROM portal_mail_requests WHERE last_sent_at < now() - interval '1 day'"
    )
    .execute(db)
    .await?;
    let claims =
        sqlx::query!("DELETE FROM mail_deliveries WHERE claimed_at < now() - interval '30 days'")
            .execute(db)
            .await?;
    let sessions = sqlx::query!(
        "DELETE FROM portal_sessions
          WHERE expires_at < now() - make_interval(days => $1)
             OR revoked_at < now() - make_interval(days => $1)",
        session_days,
    )
    .execute(db)
    .await?;
    Ok([registrations, resets, slots, claims, sessions]
        .iter()
        .map(sqlx::postgres::PgQueryResult::rows_affected)
        .sum())
}
