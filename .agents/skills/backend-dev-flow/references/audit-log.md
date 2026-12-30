# Audit Log — `crates/platform/src/audit.rs`

Rule S02: every mutation writes one audit entry in the same transaction as the change.
Reads are never audited. The audit write happens in the service, not in the handler, so it
commits or rolls back together with the data.

## Table

Migrations `20261230100000` and `20261230130001`. Columns: actor id and type (`user` or `system`), Tenant, action, entity id, payload,
request id, time.

- Append-only (S17): the role `aksara_app` has `INSERT` and `SELECT` only. `purge_audit_logs()` runs as the owner and deletes rows older
  than 2 years; the schedule `retention.audit_logs` calls it each night. Nothing else deletes a row.
- `record` takes the request id from the running request. A job and a spawned task have none.
- The payload of a participant names the changed fields, never the values (S28).
- `tenant_id` has no writer yet. The Portal adds it to `AuditEntry` with its first module.

Tests: `apps/core-api/tests/it/platform_grants.rs` and `crates/platform/src/audit.rs`.

## Write an entry

```rust
audit::record(
    &mut *tx,
    AuditEntry::new(actor, "event_packages.update", id).with_payload(json!({ "before": before, "after": after })),
)
.await?;
```

## Use in a service

```rust
pub async fn delete(&self, actor: &Actor, id: Uuid) -> Result<(), EventPackageError> {
    let mut tx = self.db.begin().await?;
    if !repository::soft_delete(&mut *tx, id).await? {
        return Err(EventPackageError::NotFound(id));
    }
    audit::record(&mut *tx, AuditEntry::new(actor, "event_packages.delete", id)).await?;
    tx.commit().await?;
    Ok(())
}
```

Action names: `<module>.<verb>` with verbs `create`, `update`, `delete`, `restore`, or the
domain action (`orders.cancel`, `invoices.void`).

## Test

```rust
#[sqlx::test]
async fn delete_writes_audit_entry(pool: PgPool) {
    let svc = EventPackageService::new(pool.clone());
    let actor = Actor::system();
    let package = svc.create(&actor, request("EDP-001")).await.unwrap();

    svc.delete(&actor, package.id).await.unwrap();

    let actions: Vec<String> = sqlx::query_scalar!(
        "SELECT action FROM audit_logs WHERE entity_id = $1 ORDER BY created_at",
        package.id,
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(actions, ["event_packages.create", "event_packages.delete"]);
}
```
