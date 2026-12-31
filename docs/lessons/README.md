# Lessons learned

Mistakes and incidents that must not repeat, one rule each. Agents read this index before work starts, and
each rule also moves to the file an agent reads at the moment of the mistake (`lessons-learned` skill → Fold).

Find: `node docs/lessons/lessons.mjs find <keyword> ...`
Check: `node docs/lessons/lessons.mjs check`

A row with status `folded → <file>` has no entry file any more: its rule lives in that file.

## Index

| ID | Date | Area | Rule | Keywords | Status |
|---|---|---|---|---|---|
| L001 | 2026-12-30 | process | Ask the user every question through the selectable question tool, never as a list in chat. | ask, question, AskUserQuestion, dialog, approval, start-bundle, notification | active |
| L002 | 2026-12-30 | docs | Run a code example at the installed versions before you write it into a skill or a rule. | example, skill, library, version, svelte, axum, probe, template | active |
| L003 | 2026-12-30 | frontend | Leave `novalidate` off a Superforms form. Avoid the browser bubble with the input type instead. | superforms, form, novalidate, validation, frontend | active |
| L004 | 2026-12-30 | process | Before the Ready stop, show the owner the entities and one filled example in business words. | discovery, data model, rbac, organization, division, position, role | active |
| L005 | 2026-12-30 | frontend | Give a Superforms form that starts from a record its own id, and let the action take the posted id. | superforms, form, id, page data, empty, frontend | active |
| L006 | 2026-12-30 | backend | Capture logs in a test with capture_logs of platform::test_support, and assert that the capture is not empty. | tracing, log, flaky, parallel, secret, test | active |
| L007 | 2026-12-31 | frontend | Read the data of all queries that a condition joins in one $derived.by, each time and before the condition. | tanstack, query, skeleton, svelte, derived, loading, frontend | active |
| L008 | 2026-12-31 | backend | After a wait for a row lock, write a time with clock_timestamp(), never with now(). | postgres, now, clock_timestamp, lock, race, session | active |
| L009 | 2026-12-31 | frontend | A page with a form, or one that leads to a form without a reload, uses strict-origin, never no-referrer. | referrer, origin, csrf, form, sveltekit, 403 | active |
| L010 | 2026-12-31 | tooling | Run brew install --dry-run first. When it lists a compiler or a runtime, take the checked release binary. | homebrew, brew, install, disk, mailpit | active |
| L011 | 2026-12-31 | process | Before a plan moves a file into a shared package, compare its imports with the rule of that package. | plan, web-core, move, shared, import | active |
| L012 | 2026-12-31 | test | After a scratch worktree built into the shared target directory, touch the Rust sources before a RED run. | cargo, target, red, stale, worktree, test | active |
| L013 | 2026-12-31 | test | A browser case of a confirm question presses both buttons and checks the address and the page after each one. | dialog, confirm, draft, back, playwright, uat | active |
| L014 | 2026-12-31 | test | Set ADDRESS_HEADER on a UAT server only for the scripted run. A normal browser does not send that header. | uat, ADDRESS_HEADER, x-forwarded-for, sign-in, 500, orca | active |
| L015 | 2027-01-01 | backend | Lock a row that other tables point to with FOR NO KEY UPDATE, never with FOR UPDATE. | postgres, lock, for update, foreign key, deadlock, sign-in | active |
| L016 | 2027-01-01 | test | Run a statement count test through the router on one connection, with a session whose last_seen_at is fresh. | count_queries, t09, flaky, pool, connection, last_seen_at | active |
