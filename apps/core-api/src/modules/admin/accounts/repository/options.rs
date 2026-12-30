//! SQL of the options endpoints (BR25): id, label, and hint only.

use sqlx::{PgConnection, Postgres, QueryBuilder};

use platform::{
    options::{MAX_OPTIONS, OptionDto, OptionFilter},
    search::escape_like,
};

/// The deepest Division tree (OR1). It also stops the walk if a cycle ever existed.
const MAX_DEPTH: i32 = 10;

/// Roles of active Divisions, sorted by label "<Division> · <Position>". The hint is the path of the
/// parent Divisions, top first. `with_super` keeps the system Roles. A search matches the Division or
/// the Position name.
pub(in crate::modules::admin::accounts) async fn role_options(
    conn: &mut PgConnection,
    filter: &OptionFilter,
    with_super: bool,
) -> sqlx::Result<Vec<OptionDto>> {
    let mut qb = QueryBuilder::<Postgres>::new(
        "WITH RECURSIVE picked AS (
            SELECT r.id, d.parent_id, d.name AS division, p.name AS position
              FROM admin_roles r
              JOIN admin_divisions d ON d.id = r.division_id
              JOIN admin_positions p ON p.id = r.position_id
             WHERE d.status = 'active'",
    );
    if !with_super {
        qb.push(" AND NOT p.is_system");
    }
    match filter {
        OptionFilter::First => {}
        OptionFilter::Search(q) => {
            let pattern = escape_like(q);
            qb.push(" AND (d.name ILIKE '%' || ")
                .push_bind(pattern.clone())
                .push(" || '%' OR p.name ILIKE '%' || ")
                .push_bind(pattern)
                .push(" || '%')");
        }
        OptionFilter::Ids(ids) => {
            qb.push(" AND r.id = ANY(").push_bind(ids.clone()).push(")");
        }
    }
    qb.push(" ORDER BY d.name, p.name, r.id LIMIT ")
        .push_bind(MAX_OPTIONS);
    qb.push(
        "), chain AS (
            SELECT picked.id, a.parent_id, a.name, 1 AS depth
              FROM picked JOIN admin_divisions a ON a.id = picked.parent_id
            UNION ALL
            SELECT chain.id, a.parent_id, a.name, chain.depth + 1
              FROM chain JOIN admin_divisions a ON a.id = chain.parent_id
             WHERE chain.depth < ",
    );
    qb.push_bind(MAX_DEPTH);
    qb.push(
        ")
        SELECT picked.id, picked.division || ' · ' || picked.position AS label,
               (SELECT string_agg(chain.name, ' / ' ORDER BY chain.depth DESC)
                  FROM chain WHERE chain.id = picked.id) AS hint
          FROM picked
         ORDER BY picked.division, picked.position, picked.id",
    );
    qb.build_query_as().fetch_all(conn).await
}
