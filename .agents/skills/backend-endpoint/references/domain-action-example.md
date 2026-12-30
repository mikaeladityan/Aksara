# Example — Domain Action with a State Transition

`POST /orders/{id}/cancel`: the service locks the row, checks the transition, writes the
audit entry, and commits. The handler checks the permission and calls the service once.

```rust
// service.rs
/// Cancels an order. Errors: `NotFound`, `InvalidTransition` when the order is already paid.
pub async fn cancel(&self, actor: &Actor, id: Uuid) -> Result<OrderDto, OrderError> {
    let mut tx = self.db.begin().await?;
    // FOR UPDATE: two concurrent cancels cannot both pass the check.
    let order = repository::find_by_id_for_update(&mut *tx, id)
        .await?
        .ok_or(OrderError::NotFound(id))?;
    if !order.status.can_transition_to(OrderStatus::Cancelled) {
        return Err(OrderError::InvalidTransition { from: order.status, to: OrderStatus::Cancelled });
    }
    let updated = repository::set_status(&mut *tx, id, OrderStatus::Cancelled).await?;
    audit::record(&mut *tx, AuditEntry::new(actor, "orders.cancel", id)).await?;
    tx.commit().await?;
    Ok(updated.into())
}
```

```rust
// handlers.rs
#[utoipa::path(
    post, path = "/{id}/cancel", tag = TAG,
    params(("id" = Uuid, Path, description = "Order id")),
    security(("bearer" = [])),
    responses(
        (status = 200, body = OrderDto),
        (status = 400, body = ErrorBody),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody),
        (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody, description = "Order cannot be cancelled in its current status"),
    ),
)]
pub(super) async fn cancel(
    actor: Actor,
    State(svc): State<OrderService>,
    ValidatedPath(id): ValidatedPath<Uuid>,
) -> Result<Json<OrderDto>, AppError> {
    actor.require(Permission::OrdersWrite)?;
    Ok(Json(svc.cancel(&actor, id).await?))
}
```
