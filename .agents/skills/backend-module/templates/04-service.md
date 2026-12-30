# Template 04 — `service.rs`

Business rules, transactions, audit (A04, D03, S02). No `axum` imports.

```rust
use sqlx::PgPool;
use uuid::Uuid;

use super::{
    dto::{ListEventPackagesQuery, EventPackageDto, EventPackageRequest},
    error::EventPackageError,
    repository::{self, EventPackageWrite},
};
use crate::permission::Actor;
use platform::{
    audit::{self, AuditEntry},
    db::is_unique_violation,
    pagination::{self, Cursor, CursorPage, Sort},
};

#[derive(Clone)]
pub struct EventPackageService {
    db: PgPool,
}

impl EventPackageService {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    /// Returns one active package.
    /// Errors: `NotFound` when no active package has this id.
    pub async fn get(&self, id: Uuid) -> Result<EventPackageDto, EventPackageError> {
        repository::find_by_id(&self.db, id)
            .await?
            .map(EventPackageDto::from)
            .ok_or(EventPackageError::NotFound(id))
    }

    /// Returns one page of active event_packages, newest first by default.
    /// Errors: `Page` for an unknown sort key or a bad cursor.
    pub async fn list(&self, query: ListEventPackagesQuery) -> Result<CursorPage<EventPackageDto>, EventPackageError> {
        let sort = Sort::parse(query.sort.as_deref(), repository::DEFAULT_SORT)?;
        let cursor = query.cursor.as_deref().map(|raw| Cursor::decode(raw, sort)).transpose()?;
        let limit = pagination::limit(query.limit);
        let rows = repository::list(&self.db, sort, cursor.as_ref(), limit).await?;
        let page = CursorPage::from_rows(rows, limit, sort, |p| {
            (repository::sort_value(p, sort.key), p.id)
        })?;
        Ok(page.map(EventPackageDto::from))
    }

    /// Creates a package.
    /// Errors: `DuplicateCode` when an active package already uses the code.
    pub async fn create(&self, actor: &Actor, input: EventPackageRequest) -> Result<EventPackageDto, EventPackageError> {
        let mut tx = self.db.begin().await?;
        let package = repository::insert(&mut *tx, Uuid::now_v7(), write_data(&input))
            .await
            .map_err(|err| map_write_error(err, &input.code))?;
        audit::record(&mut *tx, AuditEntry::new(actor, "event_packages.create", package.id)).await?;
        tx.commit().await?;
        Ok(package.into())
    }

    /// Replaces all editable fields of a package.
    /// Errors: `NotFound`, `DuplicateCode`.
    pub async fn replace(
        &self,
        actor: &Actor,
        id: Uuid,
        input: EventPackageRequest,
    ) -> Result<EventPackageDto, EventPackageError> {
        let mut tx = self.db.begin().await?;
        let package = repository::update(&mut *tx, id, write_data(&input))
            .await
            .map_err(|err| map_write_error(err, &input.code))?
            .ok_or(EventPackageError::NotFound(id))?;
        let payload = serde_json::json!({ "code": input.code, "name": input.name, "price": input.price });
        audit::record(&mut *tx, AuditEntry::new(actor, "event_packages.update", id).with_payload(payload))
            .await?;
        tx.commit().await?;
        Ok(package.into())
    }

    /// Soft-deletes a package. The code becomes free for a new package.
    /// Errors: `NotFound`.
    pub async fn delete(&self, actor: &Actor, id: Uuid) -> Result<(), EventPackageError> {
        let mut tx = self.db.begin().await?;
        if !repository::soft_delete(&mut *tx, id).await? {
            return Err(EventPackageError::NotFound(id));
        }
        audit::record(&mut *tx, AuditEntry::new(actor, "event_packages.delete", id)).await?;
        tx.commit().await?;
        Ok(())
    }
}

fn write_data(input: &EventPackageRequest) -> EventPackageWrite<'_> {
    EventPackageWrite { code: &input.code, name: &input.name, price: input.price }
}

/// Turns constraint violations into business errors (E03).
fn map_write_error(err: sqlx::Error, code: &str) -> EventPackageError {
    if is_unique_violation(&err) {
        EventPackageError::DuplicateCode(code.to_owned())
    } else {
        EventPackageError::Db(err)
    }
}
```

Notes:
- An early `return Err(..)` or `?` drops `tx` without `commit()`, which rolls back.
- Reads use the pool directly (`&self.db`); writes always use a transaction because of the audit entry.
- Aim for ≤ 50 lines per method; clippy fails above 60 (G11). Extract private functions in this file.
