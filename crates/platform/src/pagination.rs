//! Keyset pagination for list endpoints (D10) with a whitelisted sort (D05).
//!
//! A list query carries `limit`, `sort` (`name` ascending, `-name` descending), and `cursor`.
//! The cursor is opaque to the client: base64url JSON of the sort key, the direction, the last
//! sort value, and the last id. The keyset condition compares `(column, id)` as a row, so rows
//! with equal sort values are neither skipped nor repeated. Every value is bound (D04).

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use serde::{Deserialize, Serialize};
#[cfg(any(test, feature = "test-support"))]
use sqlx::AssertSqlSafe;
use sqlx::{Postgres, QueryBuilder};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::error::AppError;

pub const DEFAULT_LIMIT: u16 = 20;
pub const MAX_LIMIT: u16 = 100;
/// Upper bound on the encoded cursor, so one query string cannot carry a large payload.
pub const MAX_CURSOR_LEN: usize = 512;
/// Rows of the sort index that one list search reads before it falls back to the trigram read
/// (ADR 0011, BR3). One constant: a change needs the probe again.
pub const SEARCH_WINDOW: i64 = 5_000;

/// Errors of the list primitives. A module wraps it (`#[error(transparent)] Page(#[from]
/// PageError)`) and maps it with `AppError::from` (E01).
#[derive(Debug, thiserror::Error)]
pub enum PageError {
    /// Unknown sort key. Fixed message: the response never echoes the input.
    #[error("invalid sort")]
    InvalidSort,
    /// Cursor too long, malformed, or made for another sort.
    #[error("invalid cursor")]
    InvalidCursor,
    #[error("encode cursor")]
    Encode(#[from] serde_json::Error),
}

impl From<PageError> for AppError {
    fn from(err: PageError) -> Self {
        match err {
            PageError::InvalidSort | PageError::InvalidCursor => Self::BadRequest(err.to_string()),
            PageError::Encode(err) => Self::Internal(err.into()),
        }
    }
}

/// The page size to use. Query DTOs also validate `limit` with `range(min = 1, max = 100)` so a
/// bad value gets a 422 that names the field; the clamp is the second line of defense.
pub fn limit(requested: Option<u16>) -> u16 {
    requested.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT)
}

/// A module's sort whitelist (D05). Implement it on a field-less enum.
///
/// The column must be `NOT NULL`: a row comparison with NULL is never true, so rows with a NULL
/// sort value would drop out of later pages.
pub trait SortKey: Copy + Eq + Sized + 'static {
    /// URL name and value of every key, for example `[("name", Self::Name)]`.
    const KEYS: &'static [(&'static str, Self)];

    /// SQL column for `ORDER BY` and the keyset condition. A code constant, never input (D04).
    fn column(self) -> &'static str;

    /// Type of the column. `Cursor::decode` rejects a cursor value of another type, so a forged
    /// cursor is 400 instead of a Postgres type error (500).
    fn kind(self) -> SortKind;

    fn name(self) -> &'static str {
        Self::KEYS
            .iter()
            .find(|(_, key)| *key == self)
            .map_or("", |(name, _)| name)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SortDir {
    #[serde(rename = "a")]
    Asc,
    #[serde(rename = "d")]
    Desc,
}

/// The `dir` query of an admin list. A query-only enum: `IntoParams` does not register it, so
/// `ApiDoc` lists it (`app.rs`). The name is global in `openapi.json`.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum AdminSortDir {
    Asc,
    Desc,
}

impl From<AdminSortDir> for SortDir {
    fn from(dir: AdminSortDir) -> Self {
        match dir {
            AdminSortDir::Asc => Self::Asc,
            AdminSortDir::Desc => Self::Desc,
        }
    }
}

impl SortDir {
    fn sql(self) -> &'static str {
        match self {
            Self::Asc => "ASC",
            Self::Desc => "DESC",
        }
    }

    /// Row comparison that selects the rows after the cursor in this direction.
    fn after(self) -> &'static str {
        match self {
            Self::Asc => ">",
            Self::Desc => "<",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sort<K> {
    pub key: K,
    pub dir: SortDir,
}

impl<K: SortKey> Sort<K> {
    /// Parses `name` or `-name`. `None` gives `default`. An unknown key is 400 with a fixed
    /// message, so the response never echoes the input.
    pub fn parse(raw: Option<&str>, default: Self) -> Result<Self, PageError> {
        let Some(raw) = raw else {
            return Ok(default);
        };
        let (dir, name) = match raw.strip_prefix('-') {
            Some(name) => (SortDir::Desc, name),
            None => (SortDir::Asc, raw),
        };
        K::KEYS
            .iter()
            .find(|(key_name, _)| *key_name == name)
            .map(|(_, key)| Self { key: *key, dir })
            .ok_or(PageError::InvalidSort)
    }

    /// Adds ` ORDER BY <column> <dir>, id <dir>` without a limit, for example the window of a
    /// hybrid search (ADR 0011).
    pub fn push_order(self, qb: &mut QueryBuilder<Postgres>) {
        let dir = self.dir.sql();
        qb.push(" ORDER BY ")
            .push(self.key.column())
            .push(" ")
            .push(dir)
            .push(", id ")
            .push(dir);
    }

    /// Adds `ORDER BY <column> <dir>, id <dir> LIMIT <limit + 1>`. The extra row tells
    /// `CursorPage::from_rows` whether another page exists.
    pub fn push_order_and_limit(self, qb: &mut QueryBuilder<Postgres>, limit: u16) {
        self.push_order(qb);
        qb.push(" LIMIT ").push_bind(i64::from(limit) + 1);
    }
}

/// Column type of a sort key; one per `SortValue` variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortKind {
    Text,
    Int,
    Time,
    Uuid,
}

/// The last sort value of a page. One variant per column type that a list sorts on.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum SortValue {
    #[serde(rename = "s")]
    Text(String),
    #[serde(rename = "i")]
    Int(i64),
    #[serde(rename = "t", with = "time::serde::rfc3339")]
    Time(OffsetDateTime),
    #[serde(rename = "u")]
    Uuid(Uuid),
}

impl SortValue {
    fn kind(&self) -> SortKind {
        match self {
            Self::Text(_) => SortKind::Text,
            Self::Int(_) => SortKind::Int,
            Self::Time(_) => SortKind::Time,
            Self::Uuid(_) => SortKind::Uuid,
        }
    }
}

/// Position after the last row of a page. Opaque to the client.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Cursor {
    #[serde(rename = "k")]
    key: String,
    #[serde(rename = "d")]
    dir: SortDir,
    #[serde(rename = "v")]
    value: SortValue,
    #[serde(rename = "id")]
    id: Uuid,
}

impl Cursor {
    fn encode(&self) -> Result<String, PageError> {
        let json = serde_json::to_vec(self)?;
        Ok(URL_SAFE_NO_PAD.encode(json))
    }

    /// Decodes a client cursor for this sort. A cursor that is too long, malformed, made for
    /// another sort, or with a control character in its text is 400 with a fixed message. The cursor needs no signature: it only selects
    /// rows that the same query, with its own filters and scope, already allows.
    pub fn decode<K: SortKey>(raw: &str, sort: Sort<K>) -> Result<Self, PageError> {
        if raw.len() > MAX_CURSOR_LEN {
            return Err(PageError::InvalidCursor);
        }
        let bytes = URL_SAFE_NO_PAD
            .decode(raw)
            .map_err(|_| PageError::InvalidCursor)?;
        let cursor: Self = serde_json::from_slice(&bytes).map_err(|_| PageError::InvalidCursor)?;
        if cursor.key != sort.key.name()
            || cursor.dir != sort.dir
            || cursor.value.kind() != sort.key.kind()
            || matches!(&cursor.value, SortValue::Text(v) if v.chars().any(char::is_control))
        {
            return Err(PageError::InvalidCursor);
        }
        Ok(cursor)
    }

    /// Adds ` AND (<column>, id) <op> ($value, $id)`. Call it after the `WHERE` clause.
    pub fn push_after<K: SortKey>(&self, qb: &mut QueryBuilder<Postgres>, sort: Sort<K>) {
        qb.push(" AND (")
            .push(sort.key.column())
            .push(", id) ")
            .push(sort.dir.after())
            .push(" (");
        match &self.value {
            SortValue::Text(v) => qb.push_bind(v.clone()),
            SortValue::Int(v) => qb.push_bind(*v),
            SortValue::Time(v) => qb.push_bind(*v),
            SortValue::Uuid(v) => qb.push_bind(*v),
        };
        qb.push(", ").push_bind(self.id).push(")");
    }
}

/// One page of a list (H04: `{ items, next_cursor }`, never a bare array).
#[derive(Debug, Serialize, ToSchema)]
pub struct CursorPage<T> {
    pub items: Vec<T>,
    /// Pass it back as `cursor` for the next page. `null` on the last page.
    pub next_cursor: Option<String>,
}

impl<T> CursorPage<T> {
    /// Builds a page from up to `limit + 1` rows. `position` returns a row's sort value and id.
    pub fn from_rows<K: SortKey>(
        mut rows: Vec<T>,
        limit: u16,
        sort: Sort<K>,
        position: impl Fn(&T) -> (SortValue, Uuid),
    ) -> Result<Self, PageError> {
        let has_more = rows.len() > usize::from(limit);
        rows.truncate(usize::from(limit));
        let next_cursor = match rows.last() {
            Some(last) if has_more => {
                let (value, id) = position(last);
                let cursor = Cursor {
                    key: sort.key.name().to_owned(),
                    dir: sort.dir,
                    value,
                    id,
                };
                Some(cursor.encode()?)
            }
            _ => None,
        };
        Ok(Self {
            items: rows,
            next_cursor,
        })
    }

    /// Converts the items, for example from the model to the response DTO (H04).
    pub fn map<U>(self, f: impl FnMut(T) -> U) -> CursorPage<U> {
        CursorPage {
            items: self.items.into_iter().map(f).collect(),
            next_cursor: self.next_cursor,
        }
    }
}

/// Test only: the plan nodes of `sql` as (node type, index name), for a generic plan (BR2, N3).
/// Sequential scans are off, so a missing index shows as a `Seq Scan`. Costs and times are never
/// asserted (T12).
#[cfg(any(test, feature = "test-support"))]
#[allow(
    clippy::unwrap_used,
    reason = "test helper: a failed query must stop the test"
)]
pub async fn plan_nodes(pool: &sqlx::PgPool, sql: &str) -> Vec<(String, Option<String>)> {
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("SET LOCAL enable_seqscan = off")
        .execute(&mut *tx)
        .await
        .unwrap();
    // Test only: the text is EXPLAIN plus the SQL of the product's own query builder. The simple
    // protocol (`raw_sql`) sends it without binds, so Postgres infers the parameter types itself.
    let explain = format!("EXPLAIN (GENERIC_PLAN, FORMAT JSON) {sql}");
    let row = sqlx::raw_sql(AssertSqlSafe(explain))
        .fetch_one(&mut *tx)
        .await
        .unwrap();
    let plan: serde_json::Value = sqlx::Row::try_get(&row, 0).unwrap();
    tx.rollback().await.unwrap();

    let mut nodes = Vec::new();
    collect_plan_nodes(plan.pointer("/0/Plan").unwrap(), &mut nodes);
    nodes
}

#[cfg(any(test, feature = "test-support"))]
fn collect_plan_nodes(node: &serde_json::Value, nodes: &mut Vec<(String, Option<String>)>) {
    if let Some(kind) = node.get("Node Type").and_then(|v| v.as_str()) {
        nodes.push((
            kind.to_owned(),
            node.get("Index Name")
                .and_then(|v| v.as_str())
                .map(str::to_owned),
        ));
    }
    for child in node
        .get("Plans")
        .and_then(|v| v.as_array())
        .into_iter()
        .flatten()
    {
        collect_plan_nodes(child, nodes);
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use sqlx::{PgPool, Postgres, QueryBuilder};
    use uuid::Uuid;

    use super::{
        Cursor, CursorPage, PageError, Sort, SortDir, SortKey, SortKind, SortValue, limit,
        plan_nodes,
    };
    use crate::error::AppError;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum ItemSort {
        Name,
        Created,
    }

    impl SortKey for ItemSort {
        const KEYS: &'static [(&'static str, Self)] =
            &[("name", Self::Name), ("created_at", Self::Created)];

        fn column(self) -> &'static str {
            match self {
                Self::Name => "name",
                Self::Created => "created_at",
            }
        }

        fn kind(self) -> SortKind {
            match self {
                Self::Name => SortKind::Text,
                Self::Created => SortKind::Time,
            }
        }
    }

    const BY_NAME: Sort<ItemSort> = Sort {
        key: ItemSort::Name,
        dir: SortDir::Asc,
    };

    #[test]
    fn limit_defaults_to_20_and_caps_at_100() {
        assert_eq!(limit(None), 20);
        assert_eq!(limit(Some(0)), 1);
        assert_eq!(limit(Some(50)), 50);
        assert_eq!(limit(Some(500)), 100);
    }

    #[test]
    fn sort_parses_whitelisted_keys_in_both_directions() {
        let asc = Sort::<ItemSort>::parse(Some("name"), BY_NAME).unwrap();
        let desc = Sort::<ItemSort>::parse(Some("-created_at"), BY_NAME).unwrap();
        let default = Sort::<ItemSort>::parse(None, BY_NAME).unwrap();

        assert_eq!((asc.key, asc.dir), (ItemSort::Name, SortDir::Asc));
        assert_eq!((desc.key, desc.dir), (ItemSort::Created, SortDir::Desc));
        assert_eq!(default, BY_NAME);
    }

    #[test]
    fn sort_rejects_unknown_keys_without_echoing_them() {
        for raw in ["price", "-", "", "name; DROP TABLE items", "--name"] {
            let err = Sort::<ItemSort>::parse(Some(raw), BY_NAME).unwrap_err();
            assert!(matches!(err, PageError::InvalidSort), "{raw}");
            let err = AppError::from(err);
            assert!(
                matches!(&err, AppError::BadRequest(m) if m == "invalid sort"),
                "{raw}"
            );
        }
    }

    fn sample_cursor(sort: Sort<ItemSort>) -> String {
        let rows = vec![
            (String::from("a"), Uuid::now_v7()),
            (String::from("b"), Uuid::now_v7()),
        ];
        let page = CursorPage::from_rows(rows, 1, sort, |(name, id)| {
            (SortValue::Text(name.clone()), *id)
        })
        .unwrap();
        page.next_cursor.unwrap()
    }

    #[test]
    fn cursor_round_trips_for_the_same_sort() {
        let raw = sample_cursor(BY_NAME);

        let cursor = Cursor::decode(&raw, BY_NAME).unwrap();

        assert_eq!(cursor.value, SortValue::Text("a".to_owned()));
    }

    #[test]
    fn forged_or_mismatched_cursor_is_bad_request() {
        let other_sort = Sort {
            key: ItemSort::Name,
            dir: SortDir::Desc,
        };
        let valid_for_other_sort = sample_cursor(other_sort);
        let too_long = "a".repeat(513);
        for raw in [
            "not base64 !",
            "bm90IGpzb24", // base64url of "not json"
            valid_for_other_sort.as_str(),
            too_long.as_str(),
        ] {
            let err = AppError::from(Cursor::decode(raw, BY_NAME).unwrap_err());
            assert!(
                matches!(&err, AppError::BadRequest(m) if m == "invalid cursor"),
                "{raw}"
            );
        }
    }

    #[test]
    fn a_text_cursor_with_a_control_character_is_bad_request() {
        for value in ["a\0b", "a\nb", "\u{7f}"] {
            let cursor = Cursor {
                key: "name".to_owned(),
                dir: SortDir::Asc,
                value: SortValue::Text(value.to_owned()),
                id: Uuid::now_v7(),
            };
            let raw = cursor.encode().unwrap();

            let err = Cursor::decode(&raw, BY_NAME).unwrap_err();

            assert!(matches!(err, PageError::InvalidCursor), "{value:?}");
        }
    }

    #[test]
    fn last_page_has_no_cursor() {
        let rows = vec![(String::from("a"), Uuid::now_v7())];

        let page = CursorPage::from_rows(rows, 1, BY_NAME, |(name, id)| {
            (SortValue::Text(name.clone()), *id)
        })
        .unwrap();

        assert_eq!(page.items.len(), 1);
        assert!(page.next_cursor.is_none());
    }

    #[derive(sqlx::FromRow)]
    struct Item {
        id: Uuid,
        name: String,
    }

    async fn fetch_page(
        pool: &PgPool,
        sort: Sort<ItemSort>,
        cursor: Option<&str>,
    ) -> CursorPage<Item> {
        let mut qb = QueryBuilder::<Postgres>::new("SELECT id, name FROM items WHERE TRUE");
        if let Some(raw) = cursor {
            Cursor::decode(raw, sort).unwrap().push_after(&mut qb, sort);
        }
        sort.push_order_and_limit(&mut qb, 7);
        let rows: Vec<Item> = qb.build_query_as().fetch_all(pool).await.unwrap();
        CursorPage::from_rows(rows, 7, sort, |item| {
            (SortValue::Text(item.name.clone()), item.id)
        })
        .unwrap()
    }

    /// 25 rows over 5 equal names: pages of 7 must return every row exactly once, in order.
    #[sqlx::test(migrations = "../../apps/core-api/migrations")]
    async fn keyset_pages_visit_every_row_once_with_duplicate_sort_values(pool: PgPool) {
        sqlx::query("CREATE TABLE items (id UUID PRIMARY KEY, name TEXT NOT NULL)")
            .execute(&pool)
            .await
            .unwrap();
        for i in 0..25 {
            sqlx::query("INSERT INTO items (id, name) VALUES ($1, $2)")
                .bind(Uuid::now_v7())
                .bind(format!("name-{}", i % 5))
                .execute(&pool)
                .await
                .unwrap();
        }

        for dir in [SortDir::Asc, SortDir::Desc] {
            let sort = Sort {
                key: ItemSort::Name,
                dir,
            };
            let mut seen = Vec::new();
            let mut cursor: Option<String> = None;
            loop {
                let page = fetch_page(&pool, sort, cursor.as_deref()).await;
                seen.extend(page.items.into_iter().map(|i| (i.name, i.id)));
                match page.next_cursor {
                    Some(next) => cursor = Some(next),
                    None => break,
                }
            }

            let unique: HashSet<_> = seen.iter().map(|(_, id)| *id).collect();
            assert_eq!(seen.len(), 25, "{dir:?}");
            assert_eq!(unique.len(), 25, "{dir:?}");
            let mut expected = seen.clone();
            expected.sort();
            if dir == SortDir::Desc {
                expected.reverse();
            }
            assert_eq!(seen, expected, "{dir:?}");
        }
    }

    #[derive(serde::Serialize, utoipa::ToSchema)]
    struct ItemDto {
        name: String,
    }

    /// A module writes `body = CursorPage<ItemDto>` in `#[utoipa::path]`; the schema must carry
    /// the envelope fields.
    #[test]
    fn cursor_page_schema_has_items_and_next_cursor() {
        use utoipa::PartialSchema;

        let schema = serde_json::to_value(CursorPage::<ItemDto>::schema()).unwrap();

        assert!(schema["properties"]["items"].is_object(), "{schema}");
        assert!(schema["properties"]["next_cursor"].is_object(), "{schema}");
        assert_eq!(schema["required"], serde_json::json!(["items"]));
    }

    /// A cursor whose value type does not match the sort column would make Postgres fail
    /// (`timestamptz < text`) and the request 500. It must be 400 instead.
    #[test]
    fn cursor_with_the_wrong_value_type_is_bad_request() {
        use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};

        let by_created = Sort {
            key: ItemSort::Created,
            dir: SortDir::Desc,
        };
        let forged = URL_SAFE_NO_PAD.encode(format!(
            r#"{{"k":"created_at","d":"d","v":{{"s":"x"}},"id":"{}"}}"#,
            Uuid::now_v7()
        ));

        let err = Cursor::decode(&forged, by_created).unwrap_err();

        assert!(matches!(err, PageError::InvalidCursor));
    }

    /// The hybrid search (ADR 0011) reads the window without a LIMIT of its own: `push_order` adds
    /// the sort alone, and `push_order_and_limit` keeps its SQL.
    #[test]
    fn push_order_adds_the_sort_without_a_limit() {
        let mut qb = QueryBuilder::<Postgres>::new("SELECT id FROM items WHERE TRUE");
        BY_NAME.push_order(&mut qb);
        assert_eq!(
            qb.sql(),
            "SELECT id FROM items WHERE TRUE ORDER BY name ASC, id ASC"
        );

        let mut limited = QueryBuilder::<Postgres>::new("SELECT id FROM items WHERE TRUE");
        BY_NAME.push_order_and_limit(&mut limited, 7);
        assert_eq!(
            limited.sql(),
            "SELECT id FROM items WHERE TRUE ORDER BY name ASC, id ASC LIMIT $1"
        );
    }

    /// The plan helper must name the index of a sorted read before the list tests rely on it.
    #[sqlx::test(migrations = "../../apps/core-api/migrations")]
    async fn plan_nodes_names_the_index_of_a_sorted_read(pool: PgPool) {
        sqlx::query("CREATE TABLE items (id UUID PRIMARY KEY, name TEXT NOT NULL)")
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query("CREATE INDEX items_name_idx ON items (name, id)")
            .execute(&pool)
            .await
            .unwrap();
        let mut qb = QueryBuilder::<Postgres>::new("SELECT id, name FROM items WHERE TRUE");
        BY_NAME.push_order_and_limit(&mut qb, 7);

        let nodes = plan_nodes(&pool, qb.sql().as_str()).await;

        assert!(
            nodes
                .iter()
                .any(|(_, index)| index.as_deref() == Some("items_name_idx")),
            "{nodes:?}"
        );
        assert!(
            nodes.iter().all(|(kind, _)| kind != "Seq Scan"),
            "{nodes:?}"
        );
    }
}
