# Admin accounts

Status: implemented.
Owner modules: `apps/core-api/src/modules/admin/accounts/`; the feature `accounts` and the route `/accounts` of `apps/admin-web` (ADR 0006, ADR 0007).

## Purpose

An Internal Admin with the right permission manages the other Internal Admins. Each `Account` holds one Role (Jabatan), one Division with one
Position. The Division tree, the Positions, the Roles, and their keys belong to [admin-organization](../admin-organization/README.md) (ADR 0020).

A **system Role** holds every key (Super Admin).

## Actors and permissions

| Actor | Can | Permission key | Scope (S05) | Status |
|---|---|---|---|---|
| Internal Admin | List and read Accounts, their Role, status, lock, last sign-in, live session count | `admin_accounts:read` | all Accounts | implemented |
| Internal Admin | Create an Account, edit name and email, change its Role, suspend, reactivate, unlock, reset the password, end all its sessions | `admin_accounts:write` | all Accounts except the own row (BR5) and Accounts with keys the actor lacks (BR8) | implemented |
| Internal Admin | Reset the MFA of another Account | `admin_accounts:write` | as above (admin-auth BR31) | implemented |

The CLI `create-admin` makes the first `Account` on an empty database as `Actor::system()`.

## Scope

In scope: Internal Admin Accounts.

Out of scope: Portal accounts, participants, an audit log screen, a second approver, an export, and a
hard delete.

## Business rules

| ID | Rule | Enforced in | Status |
|---|---|---|---|
| BR1 | A new `Account` gets a first password of 12 to 128 characters typed by the operator (admin-auth BR1) and `password_reset_required = true`. | `ValidatedJson`, service | implemented |
| BR2 | While `password_reset_required` is true, every authenticated `/admin/*` request except `GET /admin/me`, `POST /admin/me/password`, and `POST /admin/auth/logout` answers 403 `password_change_required`. `POST /admin/auth/login` is public and unaffected, so the Account can sign in and reach the password change. A successful password change clears the flag. | `authenticate_admin`, admin-auth password service | implemented |
| BR3 | An operator password reset sets a new temporary password, sets `password_reset_required`, clears the lock, and revokes every session of that `Account`, in one transaction. | service | implemented |
| BR4 | Suspend revokes every session of the `Account` in the same transaction. Reactivate revokes nothing. Unlock sets `failed_login_count = 0` and `locked_until = NULL`. | service | implemented |
| BR5 | An actor cannot edit, suspend, unlock, reset, change the Role of, or end the sessions of its own `Account` through this module (409 `own_account`). Own changes go through `/admin/me/*`. | service | implemented |
| BR6 | At least one active `Account` with no pending password reset must stay on a system Role. A suspend, a password reset, or a move that breaks this is 409 `last_super_admin`. Every such transaction first takes one transaction-scoped advisory lock with one fixed key, then locks the target row, then counts (D14). A constraint trigger backs the rule in the database (D13, `data.md`). | service, trigger | implemented |
| BR7 | Suspend, reactivate, unlock, a move, a password reset, an MFA reset, and the end of all sessions each need a `reason` of 3 to 500 characters. The audit payload holds the reason and the values before and after (S14). | `ValidatedJson`, audit | implemented |
| BR8 | An actor assigns only a Role whose keys it holds. An action on another `Account` (edit, suspend, reactivate, unlock, reset, move, end sessions) needs every key of that `Account`. A system Role, and an `Account` on it, needs a Super Admin actor. A violation is 403 `permission_not_held`. | service | implemented |
| BR10 | A Role of a hidden Division accepts no `Account` (409 `inactive`). | service | implemented |
| BR11 | The email is unique in lower case (409 `email_taken`); the name is trimmed. | DB constraints mapped in the repository | implemented |
| BR12 | Lists use keyset pagination, at most 100 rows, sort columns from an enum (D05, D10). The accounts search matches `name` and `email` by prefix or substring with `ILIKE`, bounded to 100 characters. | repository | implemented |
| BR12a | Every `q` of this module (accounts, Role options) takes 3 to 100 characters and holds a run of at least 3 letters or digits (Unicode). `pg_trgm` builds trigrams from such runs only, so the index bounds every accepted pattern (S22). Any other `q` is 422. | DTO validation | implemented |
| BR13 | Every mutation writes an audit entry `admin_accounts.<action>` in its transaction (S02). | service | implemented |
| BR14 | `POST /admin/accounts/{id}/password-reset` is rate limited (S15): 10 per hour per actor and 30 per hour per client IP (IPv6 by /64), in Redis. Over the limit is 429 with `Retry-After`. The client IP comes from `ClientIp` with the BFF secret (admin-auth BR13). The counter counts attempts, also rejected ones. | Redis counter, `ClientIp` | implemented |
| BR16 | A Role selector is a searchable combobox on the options endpoint of BR25. It shows the first 20 rows, searches the server 300 ms after the text meets BR12a, and holds the selected id. The label of a stored choice comes from the record itself. | BFF, `packages/ui` | implemented |
| BR19 | An edit that changes nothing, with the current `version`, answers 200 with the stored row. It writes nothing, adds no audit row, and keeps the `version`. The request still passes its 422 and 403 checks. | service | implemented |
| BR20 | An edit form keeps the `version` it read when it opened; a refetch does not replace it. On 409 `stale_version` the form keeps the input and shows the message above "Simpan". Only "Muat ulang" fills the form with the latest row and its `version`. | `apps/admin-web` | implemented |
| BR21 | A redirect from a mutation means that it produced no result. The page navigates and shows no success toast and no form message. | `apps/admin-web` | implemented |
| BR22 | Every field id on a page is unique, also with a dialog open. The textbox of a reason dialog has the accessible name "Alasan". | `packages/ui` | implemented |
| BR23 | A reason dialog that gets 409 `invalid_state` or `stale_version` refetches the page data at once, keeps its text, disables its confirm button, and shows "Muat ulang", which closes it. The dialog keeps the action it was opened with. Every other answer shows its message only. | `apps/admin-web` | implemented |
| BR24 | Every Account has a `version`, 1 at create. A change of name, email, Role, or status adds 1. A sign-in, a lock, an unlock, a password, an MFA change, and a session change add nothing. The profile `PATCH` and the Role move send the `version` they read; another value is 409 `stale_version` and nothing changes. This check comes after the 404 and the 403 of BR8. The status actions take none. An edit that changes nothing keeps the `version` and writes nothing. | service, DB | implemented |
| BR25 | `GET /admin/roles/options` gives `id`, `label` ("<Division> · <Position>"), and `hint` (the path of the parent Divisions) of at most 20 rows. A key of admin-accounts opens it, and so does `admin_org:read`. A Role of a hidden Division is left out, and a system Role for an actor without the full access. One Account may send 300 requests per minute (429). | service, `require_reference` | implemented |

## Acceptance criteria

| ID | Given / when / then | Covered by |
|---|---|---|
| AC1 | Given an actor with `admin_accounts:write`, when it creates an Account on an active Role, then the Account can log in and gets 403 `password_change_required` on `/admin/me/sessions` until it changes its password | `a_new_account_changes_its_password_then_enrolls_mfa_then_works` |
| AC2 | Given no token, when any endpoint of this module is called, then 401; given a session without the key, then 403 | `every_endpoint_is_401_without_a_token`, `every_endpoint_is_403_without_its_key` (T02) |
| AC3 | Given the last active Super Admin, when an operator suspends it or moves it to another Role, then 409 `last_super_admin` and nothing changes | `the_last_super_admin_cannot_be_suspended_or_moved` |
| AC5 | Given a suspended Account with two live sessions, when the suspend commits, then both sessions are revoked | `suspend_revokes_every_session` |
| AC6 | Given the accounts list screen, when the operator types in the search box, then the table reloads with the matching page and the URL does not hold the text (FS11) | e2e `accounts.spec.ts` |
| AC8 | Given 150 Roles, when the operator types a Division or Position name in a Role combobox, then the matching Role appears and can be picked; without full access no system Role appears | e2e `accounts.spec.ts` |
| AC10 | Given a direct API call to the accounts list, when `q` has no run of 3 letters or digits (`ab`, `!!!`, `a.b`), then the API answers 422 | `list_bounds_q_and_limit` |
| AC11 | Given the search box or a combobox, when the typed text has no run of 3 letters or digits, then the UI sends no search request and shows the hint | e2e `accounts.spec.ts` |
| AC18 | Given the edit or the move endpoint, when the body has no `version`, or `version` 0, `-1`, or a string, then 422 on `version` and nothing changes (BR24, H06) | `a_missing_or_invalid_version_is_422` |
| AC24 | Given an Account open in two tabs, when tab 1 suspends it and tab 2 confirms "Tangguhkan", then the dialog shows "Status data sudah berubah. Muat ulang lalu coba lagi.", the page behind it shows the new status, and "Muat ulang" closes the dialog (BR23) | e2e `accounts.spec.ts` |
| AC25 | Given a reason dialog, when the answer is 409 `own_account`, `last_super_admin`, or `inactive`, a 422, or a 5xx, then the dialog shows its text, with no "Muat ulang" button and no refetch of the page data (BR23) | e2e `accounts.spec.ts` |

## Abuse cases

No table here is Tenant-owned, so the cross-Tenant case of the template does not apply.

| ID | Case | Attack | Expected result | Rule | Test | Status |
|---|---|---|---|---|---|---|
| AB2 | Super Admin by assignment | An actor without full access moves an Account to a system Role | 403 `permission_not_held` | S14, BR8 | `a_system_role_needs_a_super_admin_actor_on_create_and_move` | implemented |
| AB3 | Lockout of the platform | Suspend or move the last Super Admin; 20 parallel suspends across two Super Admins; a raw `UPDATE` or `DELETE` that bypasses the service; two parallel raw `UPDATE`s on two Super Admins | 409 `last_super_admin`; every parallel case keeps at least one; the raw `UPDATE` and the raw `DELETE` fail on the trigger; of two parallel raw writes exactly one commits | D13, D14, BR6 | `parallel_suspends_keep_one_super_admin`, `parallel_suspend_and_move_keep_one_super_admin` (T07), `the_trigger_rejects_a_raw_update_of_the_last_super_admin`, `the_trigger_rejects_a_raw_delete_of_the_last_super_admin`, `parallel_raw_updates_keep_one_super_admin` | implemented |
| AB4 | Self-service bypass | An actor unlocks or resets its own Account to skip `/admin/me/password` and its failure counter | 409 `own_account` | BR5 | `own_account_is_rejected_on_every_action` | implemented |
| AB5 | Stale session after suspend | Keep a token after the suspend | 401 on the next request (admin-auth BR10) and the sessions are revoked | S25, BR4 | `suspend_revokes_every_session` | implemented |
| AB7 | Password without change | A reset Account calls a protected endpoint with the temporary password | 403 `password_change_required` | BR2 | `a_reset_account_can_only_change_its_password` | implemented |
| AB8 | Audit without reason | Suspend without `reason` | 422 on the field; no audit row, no change | S14, BR7 | `a_missing_reason_is_422` | implemented |
| AB9 | Duplicate race | Two parallel creates with one email | One 201, one 409 | D13, BR11 | `parallel_creates_with_one_email_give_one_201` | implemented |
| AB10 | Oversized search | `q` of 10 000 characters, `limit` 1000 | 422; at most 100 rows | D10, BR12 | `list_bounds_q_and_limit` | implemented |
| AB10a | Short or trigram-free search | `q` of 2 characters, `q` = `!!!` or `a.b.c`, on the list and the options | 422 | S22, BR12a | `list_bounds_q_and_limit` | implemented |
| AB11 | Secrets in audit or logs | Create or reset an Account and read the audit payload and logs | No password or hash appears | S03 | `create_and_reset_write_no_secret` | implemented |
| AB12 | Statement count | Accounts list of 50 rows with Role names and session counts | One query | D09, T09 | `accounts_list_runs_one_query` | implemented |
| AB13 | Mass reset | A stolen operator session resets 11 Accounts in a minute | 429 after the 10th; a Redis failure is 503 and resets nothing | S15, BR14 | `the_eleventh_reset_in_an_hour_is_429` | implemented |
| AB15 | Escalation through a Super Admin target | An actor with `admin_accounts:write` only resets, suspends, unlocks, edits, moves, or ends the sessions of a Super Admin Account; or creates or moves an Account onto a Role with keys it lacks | 403 `permission_not_held` | S14, BR8 | `a_limited_actor_cannot_<action>_a_super_admin` (one per action), `a_role_with_keys_the_actor_lacks_is_403` | implemented |
| AB19 | Secrets in `Debug` | Print the create and password-reset requests with `{:?}` | `Name { *** }`; the operator password never prints (`platform` `redacted_debug!`, ADR 0010) | S03 | `debug_hides_the_operator_password` (admin/accounts dto) | implemented |
| AB21 | Version bypass | Send no `version`, `version` 0, a negative or a string `version`, a `version` above the stored one, or the `version` of another row | 422 for the invalid values; 409 `stale_version` for a wrong number; never a write | D12, BR24 | `a_missing_or_invalid_version_is_422`, `a_future_version_is_409` | implemented |
| AB23 | Take over a stronger Account | An actor with `admin_accounts:write` only resets the password of an `Account` that holds `admin_org:write` | 403 `permission_not_held` | S14, BR8 | `an_actor_cannot_act_on_an_account_that_holds_a_key_it_lacks` | implemented |
| AB24 | Read through a choice | An actor with `admin_accounts:write` and its read key calls the organization, the Positions, a Role, and the Role options | 403 on the lists and the details; the options hold three fields and no Super Admin Role | S27, BR25 | `an_accounts_operator_reads_choices_but_no_org_page` | implemented |
| AB25 | Lost update on an Account | Two operators edit one Account from the same read; ten parallel moves at one `version` | One wins; the others get 409 `stale_version` with no write and no audit row | D12, BR24 | `ten_parallel_account_moves_at_one_version_one_wins`, `a_stale_account_edit_or_move_is_409_and_nothing_changes` | implemented |
| AB26 | Sign-in during an operator action | A sign-in commits a session while `sessions/revoke`, `password-reset`, `mfa-reset`, or `suspend` waits for the `Account` row | 200; no session of the `Account` stays live | BR4, D07 | `an_operator_action_also_ends_a_session_made_while_it_waited` | implemented |
| AB27 | Deadlock on a reactivate | An operator reactivates an `Account` while another action on that `Account` holds the Super Admin lock | 200 and the other action commits; the reactivate takes that lock before the rows | D14, BR6 | `a_reactivate_survives_another_operator_action_on_the_account` | implemented |

## SOP decisions

| Rule | Decision | Reason |
|---|---|---|
| S01 | Two keys: `admin_accounts:read` and `admin_accounts:write`. Every handler starts with `actor.require` | One pair per area |
| S14 | Reason on every state or permission change; audit payload with before and after; BR8 ceiling; BR5 no own-row action | A grant is the sensitive action that S14 names |
| D10 | Keyset pagination through `platform::pagination`; one sort enum per list | Shared primitive; D05 |
| D11 | Never delete an Account | Audit rows point at the id |
| D12, D13, D14 | Each BR6 mutation takes one advisory lock, locks the target row, counts, then writes. Lock order: structure lock (organization writes only), Super Admin lock, Division, Position, Role, Account, session rows. A constraint trigger repeats the count at commit. The reactivate and the change of a temporary password fire that trigger, so they also take the Super Admin lock first | Two row locks on two Super Admins do not serialize |
| D12 (version) | A `version` column on the Account. The check runs after the lock and after BR8. The `UPDATE` also names the sent `version` | A lost update gives a clear 409 |
| S02 | A stale request and a no-op write no audit row | Nothing changed |
| S11 | No `Idempotency-Key` | No money or quota; a create is unique by email |
| S15 | Limit on the operator password reset only (BR14) | A stolen session must not reset every Account in seconds |
| S22 | Trigram index on every searched name and email | An unbounded `ILIKE` needs one |
| J02 | No job in this module | A session end is a direct `UPDATE` in the transaction |
| FD04 | The list is `paged`, 20 rows | Default list mode |
| FS11 | The search text never enters the URL. It goes to the BFF in a POST body, and from the BFF to the API as `?q=` | Names and emails must not reach the browser history or a Referer |

## Open questions

- ASSUMPTION: the operator types the temporary password and hands it over by another channel. Admin
  sends no mail (ADR 0014).

## Known limits

- An `Account` suspended by mistake is reactivated by any holder of `admin_accounts:write` who also holds its keys.
- A proxy between the BFF and the API must not log query strings, because `q` can hold a name.
