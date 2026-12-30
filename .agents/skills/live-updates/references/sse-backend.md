# SSE — backend

PostgreSQL `NOTIFY` → one listener per API process → a broadcast channel → each open stream. The code below was
compiled and run on 2026-12-30 with axum 0.8, sqlx 0.9, and tokio-util 0.7, with a real database.

## Announce a change

Inside the transaction that writes the change, so a rollback announces nothing:

```sql
SELECT pg_notify('live', $1)   -- {"kind":"import","tenant_id":"...","id":"..."}
```

- Payload: kind, Tenant, and id. Never a name, a status, or a count. PostgreSQL refuses 8 000 bytes or more.
- A job announces once per chunk. A busy source, such as exam answers, announces at most once per second per
  session.
- The channel name and the event type live in `crates/platform`.

## Hub

```rust
/// What changed, never the data itself.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiveEvent {
    pub kind: String,
    pub tenant_id: Uuid,
    pub id: Uuid,
}

#[derive(Debug, Clone)]
enum Signal {
    Changed(LiveEvent),
    /// Events may be lost: every client reads once.
    Resync,
}

type Slots = Arc<Mutex<HashMap<Uuid, usize>>>;

#[derive(Clone)]
pub struct LiveHub {
    tx: broadcast::Sender<Signal>,
    stop: CancellationToken,
    slots: Slots,
}

/// One open stream of a session. Dropping it frees the place.
pub struct Slot {
    slots: Slots,
    session: Uuid,
}

impl Drop for Slot {
    fn drop(&mut self) {
        let mut slots = self.slots.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(open) = slots.get_mut(&self.session) {
            *open -= 1;
            if *open == 0 {
                slots.remove(&self.session);
            }
        }
    }
}

/// Unnamed events only: `EventSource.onmessage` never sees an event that has a name.
fn message(kind: &str, id: Option<Uuid>) -> Event {
    Event::default().data(json!({ "kind": kind, "id": id }).to_string())
}

impl LiveHub {
    pub fn new(stop: CancellationToken) -> Self {
        Self { tx: broadcast::channel(1024).0, stop, slots: Slots::default() }
    }

    /// One listener per process, until the stop signal. It connects again after every error.
    pub async fn listen(self, db: PgPool) {
        while !self.stop.is_cancelled() {
            tokio::select! {
                () = self.stop.cancelled() => return,
                result = self.forward(&db) => if let Err(error) = result {
                    tracing::warn!(%error, "live: listener lost, connecting again");
                },
            }
            sleep(Duration::from_secs(1)).await;
        }
    }

    async fn forward(&self, db: &PgPool) -> Result<(), sqlx::Error> {
        let mut listener = PgListener::connect_with(db).await?;
        listener.listen("live").await?;
        // Also after a reconnect: the events in between are gone.
        self.send(Signal::Resync);
        loop {
            match listener.try_recv().await? {
                Some(note) => match serde_json::from_str(note.payload()) {
                    Ok(event) => self.send(Signal::Changed(event)),
                    Err(error) => tracing::warn!(%error, "live: bad payload"),
                },
                // `None` means a lost connection that is open again, not an idle channel.
                None => self.send(Signal::Resync),
            }
        }
    }

    fn send(&self, signal: Signal) {
        // An error means that nobody has a stream open: normal.
        let _ = self.tx.send(signal);
    }

    /// Takes a place for one stream, or `None` when the session has all of them. Refuse the new stream,
    /// never end an old one: its browser would connect again and push out the next one, without end.
    pub fn admit(&self, session: Uuid) -> Option<Slot> {
        let mut slots = self.slots.lock().unwrap_or_else(PoisonError::into_inner);
        let open = slots.entry(session).or_default();
        if *open >= MAX_STREAMS {
            return None;
        }
        *open += 1;
        Some(Slot { slots: self.slots.clone(), session })
    }

    pub fn stream<W, F, Fut>(&self, slot: Slot, wanted: W, still_valid: F)
        -> Sse<impl Stream<Item = Result<Event, Infallible>> + use<W, F, Fut>>
    where
        W: Fn(&LiveEvent) -> bool + Send + 'static,
        F: Fn() -> Fut + Send + 'static,
        Fut: Future<Output = bool> + Send + 'static,
    {
        let parts = (self.tx.subscribe(), self.stop.clone(), slot, interval(SESSION_CHECK), Instant::now() + MAX_LIFE);
        let events = stream::unfold((parts, wanted, still_valid), |(parts, wanted, valid)| async move {
            let (mut rx, stop, slot, mut tick, end) = parts;
            loop {
                let event = tokio::select! {
                    () = stop.cancelled() => return None,
                    () = sleep_until(end) => return None,
                    _ = tick.tick() => { if valid().await { continue } return None }
                    got = rx.recv() => match got {
                        Ok(Signal::Changed(e)) if wanted(&e) => message(&e.kind, Some(e.id)),
                        Ok(Signal::Changed(_)) => continue,
                        Ok(Signal::Resync) | Err(RecvError::Lagged(_)) => message("resync", None),
                        Err(RecvError::Closed) => return None,
                    },
                };
                return Some((Ok(event), ((rx, stop, slot, tick, end), wanted, valid)));
            }
        });
        Sse::new(events).keep_alive(KeepAlive::new().interval(KEEP_ALIVE))
    }
}
```

`MAX_STREAMS` 4 per session and process, `MAX_LIFE` 15 minutes, `SESSION_CHECK` 25 seconds, `KEEP_ALIVE` 15 seconds (ADR 0018).

- `try_recv` answers `None` only after a lost connection that is open again, never for an idle channel (sqlx
  0.9 docs). The events in between are gone, so every stream gets `resync`. The test killed the listener
  backend: the hub connected again and sent `resync`.
- `recv` hides that moment. Do not use it here.
- The listener holds one connection of the pool for the life of the process. Count it in the pool size.
- `LISTEN` needs a direct connection, not a pooler in transaction mode. The stream itself holds no connection.

## Endpoint

- `GET <base>/{id}/events`, one subject per stream. First `require`, then the scope check of the id
  (404 for another Lembaga, S09), and only then the stream.
- `wanted` compares the Tenant and the id. `still_valid` reads the session row: not revoked, not expired, and
  the key is still there.
- Answer header `X-Accel-Buffering: no`. axum sets `Cache-Control: no-cache` itself.
- `admit(session_id)` first. `None` is 429 `too_many_streams`; the client then polls. A closed tab frees its place
  at the next comment, at most 15 seconds later.
- The request timeout of `app.rs` ends at the response head, so it does not cut the stream. Keep compression
  off for `text/event-stream`.
- Document it with `content_type = "text/event-stream"` and the normal 401, 403, and 404.

## Tests

- [ ] An event of another id or another Tenant does not arrive.
- [ ] A rollback sends nothing.
- [ ] A revoked session ends the stream within 30 seconds (use a short interval in the test).
- [ ] The stop signal ends the server while a stream is open (C06).
- [ ] The fifth stream of a session is 429 and the first four stay. A closed one frees its place.
- [ ] Kill the listener connection: the open streams get `resync`, and later events arrive.
- [ ] The body holds `kind` and `id` only.
