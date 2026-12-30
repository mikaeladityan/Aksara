# Cross-Module Work — Calls, Shared Transactions, Events

Rules: A02 (only through the service), A03 (acyclic), D03 (transactions).

## Calling another module

The dependent module receives the other service in its constructor.

```rust
// modules/orders/service.rs
#[derive(Clone)]
pub struct OrderService {
    db: PgPool,
    event_packages: EventPackageService,
}

impl OrderService {
    pub fn new(db: PgPool, event_packages: EventPackageService) -> Self {
        Self { db, event_packages }
    }
}
```

```rust
// state.rs — construction order follows the dependency direction
let event_packages = EventPackageService::new(db.clone());
let orders = OrderService::new(db.clone(), event_packages.clone());
```

`orders` may `use crate::modules::event_packages::{EventPackageService, EventPackageError}` only because
`event_packages/mod.rs` re-exports them. Add a re-export when the first consumer appears (A01).

## Wrapping the other module's error

Wrap, do not re-map. The owning module keeps control of its HTTP mapping.

```rust
// modules/orders/error.rs
#[derive(Debug, thiserror::Error)]
pub enum OrderError {
    #[error("order {0} not found")]
    NotFound(Uuid),
    #[error(transparent)]
    Package(#[from] EventPackageError),
    #[error(transparent)]
    Db(#[from] sqlx::Error),
}

impl From<OrderError> for AppError {
    fn from(err: OrderError) -> Self {
        let message = err.to_string();
        match err {
            OrderError::NotFound(_) => AppError::NotFound(message),
            OrderError::Package(inner) => inner.into(),
            OrderError::Db(inner) => db::app_error(inner), // 503 pool, 504 statement timeout, else 500
        }
    }
}
```

## Sharing a transaction

The owner exposes a service method that takes the caller's connection. The caller never
touches the owner's repository.

```rust
// modules/event_packages/service.rs
impl EventPackageService {
    /// Decrements quota inside the caller's transaction.
    /// Returns `InsufficientQuota` when fewer than `qty` units are available.
    pub async fn reserve_quota(
        &self,
        conn: &mut PgConnection,
        package_id: Uuid,
        qty: i32,
    ) -> Result<(), EventPackageError> {
        let affected = repository::decrement_quota(conn, package_id, qty).await?;
        if affected == 0 {
            return Err(EventPackageError::InsufficientQuota(package_id));
        }
        Ok(())
    }
}
```

```rust
// modules/orders/service.rs
pub async fn create(&self, actor: &Actor, input: CreateOrderRequest) -> Result<OrderDto, OrderError> {
    let mut tx = self.db.begin().await?;
    let order = repository::insert_order(&mut *tx, &input).await?;
    for item in &input.items {
        self.event_packages.reserve_quota(&mut tx, item.package_id, item.qty).await?;
    }
    repository::insert_items(&mut tx, order.id, &input.items).await?; // one UNNEST insert (D09)
    audit::record(&mut *tx, AuditEntry::new(actor, "orders.create", order.id)).await?;
    tx.commit().await?;
    Ok(order.into())
}
```

`&mut tx` coerces to `&mut PgConnection`. For an `impl PgExecutor` parameter, write `&mut *tx`.

## Events and side effects

Use an event when a module must react to another module's change, but the reaction must
not fail the original request, or when a direct call would create a dependency cycle (A03).

| Need | Mechanism |
|---|---|
| May be lost (cache invalidation, metrics) | `tokio::sync::broadcast` channel in `AppState`; subscriber spawned in `main.rs` |
| Must happen (email, sheet sync, external API) | **Outbox + job**: `outbox::enqueue` in the same transaction; the worker runs the job with retries (`backend-jobs`, J02) |

Never call a downstream module from an upstream module only to trigger a side effect. That
reverses the dependency direction.
