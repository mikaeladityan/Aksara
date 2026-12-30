# <Module name> — Flows

## Status lifecycle

```mermaid
stateDiagram-v2
    [*] --> draft
    draft --> submitted: submit (orders:submit)
    submitted --> approved: approve (orders:approve)
    submitted --> draft: reject
    approved --> [*]
```

| Transition | Who | Guard | Side effects | Status |
|---|---|---|---|---|
| draft → submitted | <role> | <condition> | audit entry; outbox job `<job>` | planned |

## Main flow

```mermaid
sequenceDiagram
    actor U as User
    participant W as apps/<app> (BFF)
    participant A as apps/core-api
    participant Q as worker
    U->>W: submit form
    W->>A: POST /portal/<module>
    A->>A: validate, write, audit, outbox (one transaction)
    A-->>W: 201
    Q->>Q: process outbox job
```

## Jobs and cross-module calls

| Name | Trigger | Idempotency key | Retry | Status |
|---|---|---|---|---|
| `<job>` | outbox after <event> | <key> | <n> times, backoff | planned |
