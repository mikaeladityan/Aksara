//! SQL of the Roles and their key sets.

use sqlx::{PgConnection, PgExecutor};
use uuid::Uuid;

use crate::modules::admin::accounts::model::{ChartRole, RoleRow};

/// What a move or a create checks on the target Role.
pub(in crate::modules::admin::accounts) struct RoleTarget {
    pub division_active: bool,
    pub is_system: bool,
}

/// Locks the Division row of the Role, then the Role row (lock order: Division, Role, `Account`).
pub(in crate::modules::admin::accounts) async fn lock_role_chain(
    conn: &mut PgConnection,
    role_id: Uuid,
) -> sqlx::Result<Option<RoleTarget>> {
    let Some(active) = sqlx::query_scalar!(
        r#"SELECT d.status = 'active' AS "active!" FROM admin_divisions d
            WHERE d.id = (SELECT division_id FROM admin_roles WHERE id = $1)
              FOR UPDATE"#,
        role_id,
    )
    .fetch_optional(&mut *conn)
    .await?
    else {
        return Ok(None);
    };
    let is_system = sqlx::query_scalar!(
        "SELECT p.is_system FROM admin_roles r JOIN admin_positions p ON p.id = r.position_id
          WHERE r.id = $1 FOR UPDATE OF r",
        role_id,
    )
    .fetch_optional(conn)
    .await?;
    Ok(is_system.map(|is_system| RoleTarget {
        division_active: active,
        is_system,
    }))
}

/// True when the Role is a system Role (BR8, AB15).
pub(in crate::modules::admin::accounts) async fn role_is_system(
    conn: &mut PgConnection,
    role_id: Uuid,
) -> sqlx::Result<bool> {
    let flag = sqlx::query_scalar!(
        "SELECT p.is_system FROM admin_roles r JOIN admin_positions p ON p.id = r.position_id
          WHERE r.id = $1",
        role_id,
    )
    .fetch_optional(conn)
    .await?;
    Ok(flag.unwrap_or(false))
}

/// The stored keys of a Role, sorted.
pub(in crate::modules::admin::accounts) async fn role_keys(
    db: impl PgExecutor<'_>,
    role_id: Uuid,
) -> sqlx::Result<Vec<String>> {
    sqlx::query_scalar!(
        "SELECT permission_key FROM admin_role_permissions
          WHERE role_id = $1 ORDER BY permission_key",
        role_id,
    )
    .fetch_all(db)
    .await
}

/// The Role with its Division, its Position, and the number of Accounts on it.
pub(in crate::modules::admin::accounts) async fn find_role(
    db: impl PgExecutor<'_>,
    id: Uuid,
) -> sqlx::Result<Option<RoleRow>> {
    sqlx::query_as!(
        RoleRow,
        r#"SELECT r.id, r.version,
                  d.id AS division_id, d.name AS division_name, d.status = 'active' AS "division_active!",
                  p.id AS position_id, p.name AS position_name, p.rank AS position_rank,
                  p.is_cross_division, p.is_system,
                  (SELECT count(*) FROM admin_accounts a WHERE a.role_id = r.id) AS "account_count!"
             FROM admin_roles r
             JOIN admin_divisions d ON d.id = r.division_id
             JOIN admin_positions p ON p.id = r.position_id
            WHERE r.id = $1"#,
        id,
    )
    .fetch_optional(db)
    .await
}

/// Every Role, the system one first and then by rank. `keys` are the registry keys, so a stored
/// key that no longer exists is not counted. One statement for any number of rows (D09).
pub(in crate::modules::admin::accounts) async fn list_chart_roles(
    db: impl PgExecutor<'_>,
    keys: &[String],
) -> sqlx::Result<Vec<ChartRole>> {
    sqlx::query_as!(
        ChartRole,
        r#"SELECT r.id, r.division_id, r.version,
                  p.id AS position_id, p.name AS position_name, p.rank AS position_rank,
                  p.is_cross_division, p.is_system,
                  (SELECT count(*) FROM admin_role_permissions k
                    WHERE k.role_id = r.id AND k.permission_key = ANY($1)) AS "permission_count!",
                  (SELECT count(*) FROM admin_accounts a WHERE a.role_id = r.id) AS "account_count!"
             FROM admin_roles r
             JOIN admin_positions p ON p.id = r.position_id
            ORDER BY p.rank NULLS FIRST, p.name, r.id"#,
        keys,
    )
    .fetch_all(db)
    .await
}

/// Replaces the key set as a whole (OR6): deletes the rows that are gone, inserts the new ones.
pub(in crate::modules::admin::accounts) async fn replace_role_keys(
    conn: &mut PgConnection,
    role_id: Uuid,
    keys: &[String],
) -> sqlx::Result<()> {
    sqlx::query!(
        "DELETE FROM admin_role_permissions
          WHERE role_id = $1 AND permission_key <> ALL($2)",
        role_id,
        keys,
    )
    .execute(&mut *conn)
    .await?;
    sqlx::query!(
        "INSERT INTO admin_role_permissions (role_id, permission_key)
         SELECT $1, k FROM unnest($2::text[]) AS k
         ON CONFLICT DO NOTHING",
        role_id,
        keys,
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Adds 1 to the `version` after a key set change. `false` means the write is stale (D12).
pub(in crate::modules::admin::accounts) async fn bump_role_version(
    conn: &mut PgConnection,
    id: Uuid,
    version: i32,
) -> sqlx::Result<bool> {
    let result = sqlx::query!(
        "UPDATE admin_roles SET version = version + 1, updated_at = now()
          WHERE id = $1 AND version = $2",
        id,
        version,
    )
    .execute(conn)
    .await?;
    Ok(result.rows_affected() == 1)
}

/// What a new Role checks on its Position.
pub(in crate::modules::admin::accounts) struct PositionTarget {
    pub name: String,
    pub is_system: bool,
}

pub(in crate::modules::admin::accounts) async fn lock_position(
    conn: &mut PgConnection,
    id: Uuid,
) -> sqlx::Result<Option<PositionTarget>> {
    sqlx::query_as!(
        PositionTarget,
        "SELECT name, is_system FROM admin_positions WHERE id = $1 FOR UPDATE",
        id,
    )
    .fetch_optional(conn)
    .await
}

pub(in crate::modules::admin::accounts) async fn role_exists(
    conn: &mut PgConnection,
    division_id: Uuid,
    position_id: Uuid,
) -> sqlx::Result<bool> {
    sqlx::query_scalar!(
        r#"SELECT EXISTS (SELECT 1 FROM admin_roles
                           WHERE division_id = $1 AND position_id = $2) AS "found!""#,
        division_id,
        position_id,
    )
    .fetch_one(conn)
    .await
}

pub(in crate::modules::admin::accounts) async fn count_roles(
    conn: &mut PgConnection,
) -> sqlx::Result<i64> {
    sqlx::query_scalar!(r#"SELECT count(*) AS "count!" FROM admin_roles"#)
        .fetch_one(conn)
        .await
}

pub(in crate::modules::admin::accounts) async fn insert_role(
    conn: &mut PgConnection,
    id: Uuid,
    division_id: Uuid,
    position_id: Uuid,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO admin_roles (id, division_id, position_id) VALUES ($1, $2, $3)",
        id,
        division_id,
        position_id,
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Deletes the Role; its key rows go with it.
pub(in crate::modules::admin::accounts) async fn delete_role(
    conn: &mut PgConnection,
    id: Uuid,
) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM admin_roles WHERE id = $1", id)
        .execute(conn)
        .await?;
    Ok(())
}
