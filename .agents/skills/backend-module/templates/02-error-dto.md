# Template 02 — `error.rs` and `dto.rs`

## `error.rs`

```rust
use uuid::Uuid;

use platform::{db, error::AppError, pagination::PageError};

#[derive(Debug, thiserror::Error)]
pub enum EventPackageError {
    #[error("package {0} not found")]
    NotFound(Uuid),
    #[error("code {0} is already used")]
    DuplicateCode(String),
    /// Bad `sort` or `cursor` in a list query → 400.
    #[error(transparent)]
    Page(#[from] PageError),
    #[error(transparent)]
    Db(#[from] sqlx::Error),
}

impl From<EventPackageError> for AppError {
    fn from(err: EventPackageError) -> Self {
        let message = err.to_string();
        match err {
            EventPackageError::NotFound(_) => AppError::NotFound(message),
            EventPackageError::DuplicateCode(_) => AppError::Conflict(message),
            EventPackageError::Page(inner) => inner.into(),
            EventPackageError::Db(inner) => db::app_error(inner), // 503 pool, 504 statement timeout, else 500
        }
    }
}
```

Name variants after the business situation. Messages must be safe to show to users (E04).

## `dto.rs`

```rust
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;
use validator::Validate;

use super::model::EventPackage;

#[derive(Debug, Serialize, ToSchema)]
pub struct EventPackageDto {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    /// Price in rupiah.
    pub price: i64,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
}

impl From<EventPackage> for EventPackageDto {
    fn from(p: EventPackage) -> Self {
        Self {
            id: p.id,
            code: p.code,
            name: p.name,
            price: p.price,
            created_at: p.created_at,
            updated_at: p.updated_at,
        }
    }
}

/// Body for create (POST) and replace (PUT).
#[derive(Debug, Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct EventPackageRequest {
    #[validate(length(min = 1, max = 64))]
    pub code: String,
    #[validate(length(min = 1, max = 200))]
    pub name: String,
    #[validate(range(min = 0))]
    pub price: i64,
}

#[derive(Debug, Deserialize, IntoParams, Validate)]
#[into_params(parameter_in = Query)]
pub struct ListEventPackagesQuery {
    /// Page size, 1–100. Default 20.
    #[validate(range(min = 1, max = 100))]
    pub limit: Option<u16>,
    /// `name`, `created_at`, or one of them with `-` for descending. Default `-created_at`.
    #[validate(length(max = 32))]
    pub sort: Option<String>,
    /// `next_cursor` from the previous page. Opaque; only valid with the same `sort`.
    #[validate(length(max = 512))]
    pub cursor: Option<String>,
}
```

A list returns `CursorPage<EventPackageDto>` (`platform::pagination`): `{ items, next_cursor }`, never a
bare array (H04). The sort keys and their columns live in the repository (D05).
`limit` is `u16` so it converts losslessly to `i64` and `usize` with `From` (G04).
