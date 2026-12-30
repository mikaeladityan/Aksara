//! SQL of the Divisions. A system Division is never written by a statement here.

use sqlx::{PgConnection, PgExecutor};
use uuid::Uuid;

use crate::modules::admin::accounts::model::DivisionRow;

/// Every Division, sorted by name. One statement for any number of rows (D09); OR1 limits them.
pub(in crate::modules::admin::accounts) async fn list_divisions(
    db: impl PgExecutor<'_>,
) -> sqlx::Result<Vec<DivisionRow>> {
    sqlx::query_as!(
        DivisionRow,
        r#"SELECT id, parent_id, name, status = 'active' AS "active!", is_system, version
             FROM admin_divisions
            ORDER BY lower(name), id"#
    )
    .fetch_all(db)
    .await
}

/// One Division, locked until the end of the transaction (D14).
pub(in crate::modules::admin::accounts) async fn lock_division(
    conn: &mut PgConnection,
    id: Uuid,
) -> sqlx::Result<Option<DivisionRow>> {
    sqlx::query_as!(
        DivisionRow,
        r#"SELECT id, parent_id, name, status = 'active' AS "active!", is_system, version
             FROM admin_divisions WHERE id = $1 FOR UPDATE"#,
        id,
    )
    .fetch_optional(conn)
    .await
}

pub(in crate::modules::admin::accounts) async fn insert_division(
    conn: &mut PgConnection,
    id: Uuid,
    name: &str,
    parent_id: Option<Uuid>,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO admin_divisions (id, name, parent_id) VALUES ($1, $2, $3)",
        id,
        name,
        parent_id,
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Writes name and parent at `version`. `false` means the write is stale (D12).
pub(in crate::modules::admin::accounts) async fn update_division(
    conn: &mut PgConnection,
    id: Uuid,
    version: i32,
    name: &str,
    parent_id: Option<Uuid>,
) -> sqlx::Result<bool> {
    let result = sqlx::query!(
        "UPDATE admin_divisions
            SET name = $3, parent_id = $4, version = version + 1, updated_at = now()
          WHERE id = $1 AND version = $2 AND NOT is_system",
        id,
        version,
        name,
        parent_id,
    )
    .execute(conn)
    .await?;
    Ok(result.rows_affected() == 1)
}

/// Hides or shows. The status changes only from the other one (D12).
pub(in crate::modules::admin::accounts) async fn set_division_status(
    conn: &mut PgConnection,
    id: Uuid,
    active: bool,
) -> sqlx::Result<bool> {
    let result = sqlx::query!(
        "UPDATE admin_divisions
            SET status = CASE WHEN $2 THEN 'active'::admin_org_status
                              ELSE 'inactive'::admin_org_status END,
                version = version + 1, updated_at = now()
          WHERE id = $1 AND (status = 'active') <> $2 AND NOT is_system",
        id,
        active,
    )
    .execute(conn)
    .await?;
    Ok(result.rows_affected() == 1)
}

pub(in crate::modules::admin::accounts) async fn delete_division(
    conn: &mut PgConnection,
    id: Uuid,
) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM admin_divisions WHERE id = $1", id)
        .execute(conn)
        .await?;
    Ok(())
}

pub(in crate::modules::admin::accounts) async fn division_has_roles(
    conn: &mut PgConnection,
    id: Uuid,
) -> sqlx::Result<bool> {
    sqlx::query_scalar!(
        r#"SELECT EXISTS (SELECT 1 FROM admin_roles WHERE division_id = $1) AS "found!""#,
        id,
    )
    .fetch_one(conn)
    .await
}

/// True when an `Account` holds a Role of this Division.
pub(in crate::modules::admin::accounts) async fn division_has_accounts(
    conn: &mut PgConnection,
    id: Uuid,
) -> sqlx::Result<bool> {
    sqlx::query_scalar!(
        r#"SELECT EXISTS (SELECT 1 FROM admin_accounts a
                            JOIN admin_roles r ON r.id = a.role_id
                           WHERE r.division_id = $1) AS "found!""#,
        id,
    )
    .fetch_one(conn)
    .await
}
