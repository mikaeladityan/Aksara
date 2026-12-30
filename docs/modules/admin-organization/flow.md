# Admin organization — Flows

## A move of a Division

```mermaid
sequenceDiagram
    actor O as Operator
    participant W as apps/admin-web (BFF)
    participant A as apps/core-api
    participant D as Postgres
    O->>W: save a new parent with version 3
    W->>A: PATCH /admin/divisions/{id}
    A->>D: begin, take the structure lock, lock the Division
    A->>D: read the tree
    alt the parent is the Division itself or below it
        A-->>W: 409 division_cycle
        W-->>O: the text at the field "Induk"
    else allowed
        A->>D: update, version 4, audit, commit
        A-->>W: 200
        W-->>O: toast, the chart reloads here and in the other tabs
    end
```

## States of a Division

```mermaid
stateDiagram-v2
    [*] --> active: create
    active --> hidden: hide (no active sub-Division, no Account)
    hidden --> active: show (parent active)
    active --> [*]: delete (no sub-Division, no Role)
    hidden --> [*]: delete (no sub-Division, no Role)
```

A Position and a Role have no state: they exist, or they are deleted when nothing uses them.
