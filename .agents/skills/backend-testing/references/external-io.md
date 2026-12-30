# External IO — the Only Place for Fakes

Email, payment gateways, object storage, Google Sheets, and other third-party APIs are not
part of our system, so tests replace them with fakes. The database is part of our system and
is never faked (T04, A07).

## Prefer an enum over a trait object

An `async fn` in a trait is not dyn-compatible, so `Arc<dyn Mailer>` does not work without
boxing. An enum keeps the call site simple and needs no generics:

```rust
// crates/platform/src/mailer.rs
#[derive(Clone)]
pub enum Mailer {
    Smtp(SmtpMailer),
    Fake(FakeMailer),
}

impl Mailer {
    pub async fn send(&self, to: &str, subject: &str, body: &str) -> anyhow::Result<()> {
        match self {
            Self::Smtp(m) => m.send(to, subject, body).await,
            Self::Fake(m) => {
                m.record(to, subject, body);
                Ok(())
            }
        }
    }
}

/// Records sent messages so tests can assert on them.
#[derive(Clone, Default)]
pub struct FakeMailer {
    sent: std::sync::Arc<std::sync::Mutex<Vec<SentMail>>>,
}
```

- The fake is chosen where `AppState` is built, not in `Config`. With the first module that
  sends mail, `AppState::new` gets a `mailer: Mailer` argument and passes it to that service.
  `main.rs` and `bin/worker.rs` pass `Mailer::Smtp(..)`; `TestApp` passes `Mailer::Fake(..)`
  and keeps a clone to assert on.
- The `Fake` variant is compiled into the release binary. It is small, and it lets
  integration tests in `tests/` use it (they cannot see `#[cfg(test)]` items of the library).
- `std::sync::Mutex` is fine in `FakeMailer` because the guard is never held across `.await` (C02).

## Rules for real clients

- Timeout on every call (C04).
- Do not call them inside a DB transaction (D03). Write an outbox row in the transaction;
  a worker sends after commit.
- Map their errors to a module error variant with a safe message; log the details once.
