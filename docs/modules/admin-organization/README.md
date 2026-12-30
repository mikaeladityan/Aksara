# Admin organization

Status: implemented.
Owner modules: `apps/core-api/src/modules/admin/accounts/` (one module with the Accounts, because the rules share their locks);
the feature `organization` of `apps/admin-web` with the route `/organization`. Decision: [ADR 0020](../../architecture/0020-internal-organization.md).

## Purpose

An Internal Admin builds the structure of the Aksara team: a tree of Divisions, a ranked list of Positions, and the Roles that hold the
permission keys. An `Account` holds one Role ([admin-accounts](../admin-accounts/README.md)).

| Entity | Screen word | Example |
|---|---|---|
| `Division` | Divisi | Direksi → Operasional → Dukungan Pelanggan |
| `Position` | Posisi | 1 C-Level (lintas divisi), 2 Manager, 3 Kepala Unit, 4 Staff |
| `Role` | Jabatan | "Dukungan Pelanggan · Kepala Unit", with "Kelola akun" and one Account |

## Actors and permissions

| Actor | Can | Permission key | Status |
|---|---|---|---|
| Internal Admin | See the chart, the Positions, the Roles and their keys | `admin_org:read` | implemented |
| Internal Admin | Change Divisions, Positions, Roles, and the keys of a Role | `admin_org:write` | implemented |

A Super Admin holds the system Role, so every key. `admin_org:write` needs `admin_org:read`.

## Scope

In scope: the three entities, their order, their keys. Out of scope: act-as and approval by rank (the rank is stored for them), Portal
roles (ADR 0015), an export, an audit screen.

## Business rules

| ID | Rule | Enforced in | Status |
|---|---|---|---|
| OR1 | A Division has one parent or none. A move onto itself or below itself is 409 `division_cycle`. The depth is at most 10; there are at most 500 Divisions, 100 Positions, and 2 000 Roles (409 `limit_reached`). | service under the structure lock | implemented |
| OR2 | A Division name is unique among its siblings, a Position name everywhere; the check ignores case (409 `name_taken`). A name has 1 to 100 characters, trimmed. | unique index, `ValidatedJson` | implemented |
| OR3 | A Division is hidden only without an active sub-Division (409 `has_children`) and without an Account in its Roles (409 `has_accounts`). It is shown again only below an active parent (409 `inactive`). A hidden Division takes no new Role, no sub-Division, and no Account. Hide and show need a reason. | service | implemented |
| OR4 | A Division is deleted only without a sub-Division and without a Role, a Position only without a Role, a Role only without an Account (409 `in_use`). Deleting a Role removes its keys, so the actor must hold them (403 `permission_not_held`, as OR6). The audit row keeps the deleted values. | service, foreign keys | implemented |
| OR5 | A Role is one active Division with one normal Position. It starts with no key. A second Role of the pair is 409 `role_exists`. The pair never changes. | service, unique index | implemented |
| OR6 | A key set is replaced as a whole, with a reason. An unknown key is 422 `unknown_key`; a write key without its read key is 422 `missing_prerequisite`. An actor adds or removes only keys that it holds (403 `permission_not_held`). The change works on the next request of each holder. | service | implemented |
| OR7 | Every normal Position has a rank from 1 without a gap; 1 is the highest. A new Position gets the last rank. The new order names every normal Position once, each with the `version` that the actor read; another set or an old `version` is 409 `order_stale`. A delete closes the gap. | service, deferrable unique index | implemented |
| OR8 | The system Division, Position, and Role come from `create-admin` only. Each change is 409 `system_record`; the database refuses it too. | service, trigger | implemented |
| OR9 | A rename, a move, a Position edit, and a key set send the `version` they read; another value is 409 `stale_version` and nothing changes. An edit that changes nothing answers 200 and writes nothing. | service, conditional `UPDATE` | implemented |
| OR10 | Every change writes an audit row in its transaction, with the values before and after. | service | implemented |
| OR11 | An open form keeps its draft and its `version` when the record changes elsewhere. Only "Muat ulang" replaces them. | `apps/admin-web` | implemented |

## Acceptance criteria

| ID | Given / when / then | Covered by |
|---|---|---|
| AC1 | Given an empty chart, when the actor creates "Direksi", below it "Operasional", and in it a Jabatan from "Manager", then the chart shows all three and "Operasional · Manager" has no key | e2e `organization-positions.spec.ts`, e2e `organization.spec.ts` |
| AC2 | Given Direksi → Operasional, when the actor sets the parent of Direksi to Operasional, then 409 `division_cycle` and the chart does not change | e2e `organization.spec.ts` |
| AC3 | Given two parallel moves that would form a cycle together, when both commit, then one is 409 (T07) | `two_parallel_moves_that_form_a_cycle_leave_one` (T07) |
| AC4 | Given a Division with an Account in a sub-Division, when the actor hides it, then the text names the reason and nothing changes | e2e `organization.spec.ts` |
| AC5 | Given an empty Division, when it is hidden, then it leaves the chart, appears in "Divisi tersembunyi", and comes back with "Tampilkan lagi" | e2e `organization.spec.ts` |
| AC6 | Given Positions 1 to 4, when the actor moves the third up and saves, then the ranks are 1 to 4 in the new order; a save from an old list is 409 `order_stale` | e2e `organization-positions.spec.ts` |
| AC7 | Given a Jabatan with one Account, when the actor deletes it, then it is refused; after the Account moves away, the delete works | e2e `organization.spec.ts` |
| AC8 | Given an actor without `admin_accounts:write`, when it opens the permission dialog, then the card "Kelola akun" is off with a hint, and the API refuses it too | e2e `organization-access.spec.ts` |
| AC9 | Given a Role with an Account, when its key set changes, then the next request of the Account uses the new set | e2e `organization-access.spec.ts` |
| AC10 | Given the permission dialog open in two tabs, when both save, then the second keeps its draft and shows "Muat ulang" | e2e `organization-access.spec.ts` |
| AC11 | Given a read-only actor, when it opens `/organization`, then every sheet opens and no change button shows; without the key it is the 403 page | e2e `organization-access.spec.ts` |
| AC12 | Given the system Role, when anyone opens its sheet, then it says "Akses penuh" and has no action except the move of an Account by a Super Admin | e2e `organization-access.spec.ts` |
| AC13 | Given a search text, when it matches a Divisi, a Jabatan, or an Akun, then the chart shows the match and its parents, and the URL does not hold the text | e2e `organization.spec.ts` |
| AC14 | Given "Salin dari Jabatan…", when a source is picked, then the permissions of the source fill the draft and nothing is saved before "Simpan hak akses" | e2e `organization-access.spec.ts` |

## Abuse cases

| ID | Attack | Expected result | Status |
|---|---|---|---|
| AB1 | An actor with `admin_org:write` only gives its own Role `admin_accounts:write` | 403 `permission_not_held` | implemented |
| AB2 | A request changes or deletes the system Division, Position, or Role, or adds keys to it; also a raw SQL write | 409 `system_record`; the database refuses the raw write | implemented |
| AB3 | Ten parallel creates of one Role pair, ten parallel orders, ten parallel key set saves at one `version` | one wins each time, and the ranks stay 1 to n (T07) | implemented |
| AB4 | A Role create runs in parallel with a hide of its Division | the create ends before the hide, or it is 409 `inactive`; a hidden Division never gets a new Role | implemented |
| AB5 | The chart with 500 Divisions and 2 000 Roles | a fixed number of statements (T09) | implemented |
| AB7 | An actor deletes an unused Role with keys that it lacks, to make it again without them | 403 `permission_not_held` | implemented |
| AB6 | An order with a repeated, unknown, or system Position | 422 or 409 `order_stale`, no write | implemented |

## SOP decisions

| Rule | Decision | Reason |
|---|---|---|
| D10 | The chart and the Position list are not paged. OR1 limits their size | A tree needs all its nodes |
| D11 | Hard delete of an unused Division, Position, or Role; hide for a Division | Nothing points at an unused row, and the audit row keeps it |
| D14 | One transaction-scoped advisory lock for every structure change, then the row locks: Division, Position, Role, Account | Changes are rare; a cycle or a double rank cannot appear |
| S14 | A reason for hide, show, and a key set | A grant is a sensitive action |
| FS11 | The search text stays out of the URL. The open sheet is an id in the URL | Names of people |
