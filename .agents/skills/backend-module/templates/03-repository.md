# Template 03 — `repository.rs`

Free functions, one SQL statement each, `pub(super)` (A05). Every normal read filters
`deleted_at IS NULL` so the partial indexes apply (D11).

```rust
use sqlx::{PgExecutor, Postgres, QueryBuilder};
use uuid::Uuid;

use super::model::EventPackage;
use platform::pagination::{Cursor, Sort, SortDir, SortKey, SortKind, SortValue};

/// Sort whitelist of the list (D05). Each column is `NOT NULL` and has a `(column, id)` index.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum EventPackageSort {
    CreatedAt,
    Name,
}

impl SortKey for EventPackageSort {
    const KEYS: &'static [(&'static str, Self)] =
        &[("created_at", Self::CreatedAt), ("name", Self::Name)];

    fn column(self) -> &'static str {
        match self {
            Self::CreatedAt => "created_at",
            Self::Name => "name",
        }
    }

    /// Must match `sort_value` below; a cursor with another value type is 400.
    fn kind(self) -> SortKind {
        match self {
            Self::CreatedAt => SortKind::Time,
            Self::Name => SortKind::Text,
        }
    }
}

pub(super) const DEFAULT_SORT: Sort<EventPackageSort> = Sort {
    key: EventPackageSort::CreatedAt,
    dir: SortDir::Desc,
};

/// The row's value for the sort column, for the next cursor.
pub(super) fn sort_value(package: &EventPackage, key: EventPackageSort) -> SortValue {
    match key {
        EventPackageSort::CreatedAt => SortValue::Time(product.created_at),
        EventPackageSort::Name => SortValue::Text(package.name.clone()),
    }
}

/// Columns written by insert and update. Borrows from the request to avoid clones.
pub(super) struct EventPackageWrite<'a> {
    pub code: &'a str,
    pub name: &'a str,
    pub price: i64,
}

pub(super) async fn find_by_id(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<Option<EventPackage>> {
    sqlx::query_as!(
        EventPackage,
        r#"SELECT id, code, name, price, created_at, updated_at
           FROM event_packages
           WHERE id = $1 AND deleted_at IS NULL"#,
        id,
    )
    .fetch_optional(db)
    .await
}

/// Keyset page (D10): `limit + 1` rows after `cursor` in `sort` order. The cursor compares
/// `(column, id)` as a row, so equal sort values are neither skipped nor repeated.
/// `QueryBuilder` is not checked at compile time: the service test covers every sort key.
/// The service calls it inside `platform::db::begin_list_read` (ADR 0011). A `q` filter needs the
/// hybrid search instead (D10 → List cost).
pub(super) async fn list(
    db: impl PgExecutor<'_>,
    sort: Sort<EventPackageSort>,
    cursor: Option<&Cursor>,
    limit: u16,
) -> sqlx::Result<Vec<EventPackage>> {
    let mut qb = QueryBuilder::<Postgres>::new(
        "SELECT id, code, name, price, created_at, updated_at FROM event_packages WHERE deleted_at IS NULL",
    );
    if let Some(cursor) = cursor {
        cursor.push_after(&mut qb, sort);
    }
    sort.push_order_and_limit(&mut qb, limit);
    qb.build_query_as().fetch_all(db).await
}

pub(super) async fn insert(
    db: impl PgExecutor<'_>,
    id: Uuid,
    data: EventPackageWrite<'_>,
) -> sqlx::Result<EventPackage> {
    sqlx::query_as!(
        EventPackage,
        r#"INSERT INTO event_packages (id, code, name, price)
           VALUES ($1, $2, $3, $4)
           RETURNING id, code, name, price, created_at, updated_at"#,
        id,
        data.code,
        data.name,
        data.price,
    )
    .fetch_one(db)
    .await
}

/// Returns `None` when no active row has this id.
pub(super) async fn update(
    db: impl PgExecutor<'_>,
    id: Uuid,
    data: EventPackageWrite<'_>,
) -> sqlx::Result<Option<EventPackage>> {
    sqlx::query_as!(
        EventPackage,
        r#"UPDATE event_packages
           SET code = $2, name = $3, price = $4, updated_at = now()
           WHERE id = $1 AND deleted_at IS NULL
           RETURNING id, code, name, price, created_at, updated_at"#,
        id,
        data.code,
        data.name,
        data.price,
    )
    .fetch_optional(db)
    .await
}

/// Marks the row deleted. Returns `false` when no active row has this id.
pub(super) async fn soft_delete(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<bool> {
    let result = sqlx::query!(
        "UPDATE event_packages SET deleted_at = now(), updated_at = now()
         WHERE id = $1 AND deleted_at IS NULL",
        id,
    )
    .execute(db)
    .await?;
    Ok(result.rows_affected() > 0)
}
```

Hard-delete variant: `DELETE FROM <table> WHERE id = $1` and `rows_affected() > 0`.
The archive move and purge for soft-deleted rows live in the retention job, not here
(see `../../backend-database/references/soft-delete.md`).
