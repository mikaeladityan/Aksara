//! SQL of the system records that only `create-admin` makes (OR8, ADR 0020).

use sqlx::PgConnection;
use uuid::Uuid;

const SYSTEM_DIVISION: &str = "System";
const SYSTEM_POSITION: &str = "Super Admin";
/// The levels that come with an empty database: name, rank, and `is_cross_division` (ADR 0020).
const FIRST_POSITIONS: [(&str, i32, bool); 4] = [
    ("C-Level", 1, true),
    ("Manager", 2, false),
    ("Kepala Unit", 3, false),
    ("Staff", 4, false),
];

/// Finds or makes the system Role: the Division "System", the Position "Super Admin", and their Role.
/// The first Positions come only while no normal Position exists. `None` means that one of the two
/// names belongs to a row that is no system record; the database never turns it into one (OR8).
pub(in crate::modules::admin::auth) async fn ensure_system_role(
    conn: &mut PgConnection,
) -> sqlx::Result<Option<Uuid>> {
    sqlx::query!(
        "INSERT INTO admin_divisions (id, name, is_system) VALUES ($1, $2, true)
         ON CONFLICT (parent_id, lower(name)) DO NOTHING",
        Uuid::now_v7(),
        SYSTEM_DIVISION,
    )
    .execute(&mut *conn)
    .await?;
    sqlx::query!(
        "INSERT INTO admin_positions (id, name, is_system) VALUES ($1, $2, true)
         ON CONFLICT (lower(name)) DO NOTHING",
        Uuid::now_v7(),
        SYSTEM_POSITION,
    )
    .execute(&mut *conn)
    .await?;
    let pair = sqlx::query!(
        "SELECT d.id AS division_id, p.id AS position_id, d.is_system AND p.is_system AS \"system!\"
           FROM admin_divisions d, admin_positions p
          WHERE d.parent_id IS NULL AND lower(d.name) = lower($1) AND lower(p.name) = lower($2)",
        SYSTEM_DIVISION,
        SYSTEM_POSITION,
    )
    .fetch_one(&mut *conn)
    .await?;
    if !pair.system {
        return Ok(None);
    }
    insert_first_positions(conn).await?;
    sqlx::query!(
        "INSERT INTO admin_roles (id, division_id, position_id) VALUES ($1, $2, $3)
         ON CONFLICT (division_id, position_id) DO NOTHING",
        Uuid::now_v7(),
        pair.division_id,
        pair.position_id,
    )
    .execute(&mut *conn)
    .await?;
    let role_id = sqlx::query_scalar!(
        "SELECT id FROM admin_roles WHERE division_id = $1 AND position_id = $2",
        pair.division_id,
        pair.position_id,
    )
    .fetch_one(conn)
    .await?;
    Ok(Some(role_id))
}

async fn insert_first_positions(conn: &mut PgConnection) -> sqlx::Result<()> {
    let ids: Vec<Uuid> = FIRST_POSITIONS.iter().map(|_| Uuid::now_v7()).collect();
    let names: Vec<String> = FIRST_POSITIONS.iter().map(|p| p.0.to_owned()).collect();
    let ranks: Vec<i32> = FIRST_POSITIONS.iter().map(|p| p.1).collect();
    let across: Vec<bool> = FIRST_POSITIONS.iter().map(|p| p.2).collect();
    sqlx::query!(
        "INSERT INTO admin_positions (id, name, rank, is_cross_division)
         SELECT * FROM unnest($1::uuid[], $2::text[], $3::int4[], $4::bool[]) AS p
          WHERE NOT EXISTS (SELECT 1 FROM admin_positions WHERE NOT is_system)
         ON CONFLICT (lower(name)) DO NOTHING",
        &ids,
        &names,
        &ranks,
        &across,
    )
    .execute(conn)
    .await?;
    Ok(())
}
