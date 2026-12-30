## Backend Security Review — internal organization and Accounts on Roles

Target: branch `feature/admin-org-be`, base `74bb1f8`, reviewed at `cc4e6e4`. Reviewer: the coordinating session.

Entry points reviewed: 17 organization routes and the Account routes that take a Role.

### Must fix

None open. Two gaps were found and closed during the build:

1. `PUT /admin/positions/order` had no version, so an old list of the same Positions won without a notice (D12). It now names the `version` of each Position; 409 `order_stale`.
2. `DELETE /admin/roles/{id}` did not check the keys of the Role, so an actor could drop keys that it lacks and make the Role again (S14). It is now 403 `permission_not_held` (AB7).

### Checked, no issue

- Every handler starts with `actor.require`, or with `require_reference` for the options. Every `/admin` operation in the contract has a key, a reference, or is authenticated-only.
- Grants (S14, AB1, AB15): a key set change, a Role delete, an Account create, and a move compare with the keys of the actor, loaded from the database on the request.
- System records (OR8): refused in the service, by triggers, and by column grants. `aksara_app` cannot change `is_system` or the pair of a Role.
- Races (T07): structure lock, then Division, Position, Role, Account rows. With the locks taken out for a check, 4 of 6 race tests failed; with them, all pass.
- The last Super Admin: the service count under its lock, and the constraint trigger on `admin_accounts`.
- Limits (S22): 500 Divisions, 100 Positions, 2 000 Roles, depth 10. The chart uses a fixed number of statements.
- SQL is parameterized. The search text is escaped. Audit payloads hold names, ids, and keys, never a secret.
- No Tenant data on these tables. `cargo deny check`: advisories, bans, licenses, and sources ok.
