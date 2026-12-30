# 0020 Internal organization: Division tree, Position, Role

Status: Accepted 2026-12-30 (owner). Implemented 2026-12-31.

## Context

The first model had flat Divisions, and each Division had its own free-text Positions with keys. The same level
("Manager") was typed again in every Division, a Division had no parent, and nothing said which level is higher. The owner
wants the structure of a real company.

## Decision

- **Division** (Divisi) is a tree: `parent_id`, empty for a top Division. A name is unique among its siblings.
- **Position** (Posisi) is a master list of levels with a `rank`; 1 is the highest. `is_cross_division` marks a level that
  works across Divisions. It carries no permission.
- **Role** (Jabatan) is one Division with one Position. The pair is unique. The Role holds the permission keys. Its name is
  never stored: "<Division> · <Position>".
- An Account holds exactly one Role.
- **Super Admin** is a system Position with no rank. A Role of a system Position holds every key. The `all_permissions` flag goes away.
  The API never creates, edits, or deletes a system Position, its Division, or its Role: only `create-admin` makes them.
- The keys stay `admin_org:read` and `admin_org:write`. One key covers the Division, the Position, and the Role.
- A Division can be hidden. A Division, Position, or Role that nothing uses can be deleted; the audit row keeps its values.
- The rank changes nothing yet. "Act as" gets its own plan and security review.
- The database holds no real data, so the first migrations are rewritten and every development database is created again.

## Consequences

- The Portal roles of ADR 0015 do not change. In code, `Role` means an Internal Admin Role only inside `admin/`; the Portal uses `PortalRole`.
- The chart reads the whole tree in one answer. The API therefore limits it: 500 Divisions, 100 Positions, 2 000 Roles, and a depth of 10.
- One advisory lock serializes every change of the structure. Such changes are rare, and a cycle or a double rank is impossible.
- The guard of the last Super Admin gets simpler: only an Account change can break it.
