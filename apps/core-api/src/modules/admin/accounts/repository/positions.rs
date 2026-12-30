//! SQL of the Positions. A system Position has no rank and no statement here writes it.

use sqlx::{PgConnection, PgExecutor};
use uuid::Uuid;

use crate::modules::admin::accounts::model::PositionRow;

/// Every Position by rank, the system ones last. One statement for any number of rows (D09).
pub(in crate::modules::admin::accounts) async fn list_positions(
    db: impl PgExecutor<'_>,
) -> sqlx::Result<Vec<PositionRow>> {
    sqlx::query_as!(
        PositionRow,
        r#"SELECT p.id, p.name, p.rank, p.is_cross_division, p.is_system, p.version,
                  (SELECT count(*) FROM admin_roles r WHERE r.position_id = p.id) AS "role_count!"
             FROM admin_positions p
            ORDER BY p.rank NULLS LAST, p.name"#
    )
    .fetch_all(db)
    .await
}

pub(in crate::modules::admin::accounts) async fn find_position(
    db: impl PgExecutor<'_>,
    id: Uuid,
) -> sqlx::Result<Option<PositionRow>> {
    sqlx::query_as!(
        PositionRow,
        r#"SELECT p.id, p.name, p.rank, p.is_cross_division, p.is_system, p.version,
                  (SELECT count(*) FROM admin_roles r WHERE r.position_id = p.id) AS "role_count!"
             FROM admin_positions p
            WHERE p.id = $1"#,
        id,
    )
    .fetch_optional(db)
    .await
}

pub(in crate::modules::admin::accounts) async fn count_positions(
    conn: &mut PgConnection,
) -> sqlx::Result<i64> {
    sqlx::query_scalar!(r#"SELECT count(*) AS "count!" FROM admin_positions"#)
        .fetch_one(conn)
        .await
}

/// Inserts at the last rank (OR7). The caller holds the structure lock, so no rank is taken twice.
pub(in crate::modules::admin::accounts) async fn insert_position(
    conn: &mut PgConnection,
    id: Uuid,
    name: &str,
    is_cross_division: bool,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO admin_positions (id, name, rank, is_cross_division)
         SELECT $1, $2, COALESCE(max(rank), 0) + 1, $3 FROM admin_positions",
        id,
        name,
        is_cross_division,
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Changes name and flag and adds 1 to the `version`; `None` keeps the stored value. `false` means
/// no row matched `id` at `version`: the write is stale (D12).
pub(in crate::modules::admin::accounts) async fn update_position(
    conn: &mut PgConnection,
    id: Uuid,
    version: i32,
    name: Option<&str>,
    is_cross_division: Option<bool>,
) -> sqlx::Result<bool> {
    let result = sqlx::query!(
        "UPDATE admin_positions
            SET name = COALESCE($3, name),
                is_cross_division = COALESCE($4, is_cross_division),
                version = version + 1,
                updated_at = now()
          WHERE id = $1 AND version = $2 AND NOT is_system",
        id,
        version,
        name,
        is_cross_division,
    )
    .execute(conn)
    .await?;
    Ok(result.rows_affected() == 1)
}

/// Ranks `ids` 1 to n in one statement (OR7). Only a Position whose rank changes gets a new
/// `version`. The unique rank is checked at the end of the statement (deferrable).
pub(in crate::modules::admin::accounts) async fn set_position_order(
    conn: &mut PgConnection,
    ids: &[Uuid],
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE admin_positions p
            SET rank = o.rank::int4, version = p.version + 1, updated_at = now()
           FROM unnest($1::uuid[]) WITH ORDINALITY AS o(id, rank)
          WHERE p.id = o.id AND p.rank IS DISTINCT FROM o.rank::int4",
        ids,
    )
    .execute(conn)
    .await?;
    Ok(())
}

pub(in crate::modules::admin::accounts) async fn delete_position(
    conn: &mut PgConnection,
    id: Uuid,
) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM admin_positions WHERE id = $1", id)
        .execute(conn)
        .await?;
    Ok(())
}

/// Moves every rank below `rank` up by one (OR7).
pub(in crate::modules::admin::accounts) async fn close_rank_gap(
    conn: &mut PgConnection,
    rank: i32,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE admin_positions SET rank = rank - 1, version = version + 1, updated_at = now()
          WHERE rank > $1",
        rank,
    )
    .execute(conn)
    .await?;
    Ok(())
}
