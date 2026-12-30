# 0018 Live updates and stale pages

Status: Accepted 2026-12-30 (owner). Not implemented yet.

## Context

A page that stays open shows old data. A stale save is refused (D12), but the user learns it only after the
work is done. Some screens must follow a process: an import, an export, the proctor view.

## Decision

| Need | Channel |
|---|---|
| The own tab after a save | invalidate the query keys |
| Another tab of the same browser | `BroadcastChannel` with the account id and query keys, never data |
| Another user, page without a draft | refetch when the tab gets the focus |
| Another user, open edit form | read the record every 60 seconds while the tab is visible; a new `version` shows a banner |
| Progress of a job, proctor screen | server-sent events (SSE), with polling as the fallback |

- An SSE event holds a type and an id. The browser reads the data through the normal endpoint, so each read
  checks the key. After a connect or a reconnect the client reads once, so the server keeps no event history.
- The source is PostgreSQL `LISTEN/NOTIFY`: it sends at commit and needs no new service. One listener per API
  process feeds all its streams.
- Limits: one stream per tab, 4 per session and API process (a fifth is refused and that tab polls), 15 minutes per stream, a comment every 15 seconds, a session check
  every 25 seconds. The stream closes while the tab is hidden.

Rejected: WebSocket, because no screen sends data over the channel. The experimental broadcast plugin of
TanStack Query, because it sends the data itself between tabs.

## Consequences

- The listener needs a direct connection. A pooler in transaction mode breaks `LISTEN`.
- The public proxy must use HTTP/2 and must not buffer the stream.
- The stream limit protects the sockets of one process, so each process counts alone. With n processes a session
  can hold 4 × n idle streams. A shared counter in Redis would block a session after a crash, because nobody
  gives the places back. One API process runs today.
- The limits are defaults. The load test of the proctor screen checks them.

## Revisit when

- The load test shows that `NOTIFY` or the refetch after an event is the bottleneck.
- A screen needs two-way traffic.
- More than 4 API processes run: check the stream limit again.
