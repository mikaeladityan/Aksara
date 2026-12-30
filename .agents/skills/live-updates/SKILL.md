---
name: live-updates
description: 'Fresh data without a reload: notice when data changed in another tab or by another user, stale form banner, tab sync, polling, and one-way realtime with SSE. Use for "realtime", "SSE", "progress", "data berubah", "tab lain", "data usang".'
---

# Live Updates (backend + frontend)

Two promises: a user never overwrites a change unseen, and a user hears of it before the save.
Decision: ADR 0018. Rules: D12, C06, FD05, FD10, FD11, FD12, DS-M09.

**State on 2026-12-30:** `version` and 409 `stale_version` exist for Accounts, Divisions, Positions, and Roles. The tab channel,
the banner, and SSE do not exist. The first screen that needs one builds it as written here.

| Reference | Read when |
|---|---|
| `references/stale-data.md` | Any screen that lists, shows, or edits a stored record |
| `references/sse-backend.md` | The API or the worker must announce a change |
| `references/sse-frontend.md` | A screen follows a job or a running session |

## Choose the channel

Take the first row that fits. Each row costs more than the row above.

| # | Who changed it | Channel | Delay |
|---|---|---|---|
| 1 | This tab | invalidate the query keys (FD05) | none |
| 2 | Another tab of this browser | tab channel (FD10) | none |
| 3 | Another user, page without a draft | refetch on focus | until the user returns |
| 4 | Another user, open edit form | read the record every 60 seconds while visible (FD11) | 60 s |
| 5 | A job, or a running session | SSE, only when `ui.md` names the screen (FD12) | about 1 s |

Do not use SSE for a list, a badge, or a form. Do not add WebSocket: no screen sends data over the channel.

## Always

- Every edit sends the `version` that it read. The server refuses an old one (D12). The rows above are a
  service to the user. This check is the protection.
- An event, a tab message, and a poll carry no business data. Each one only starts a normal read, and that
  read checks the key and the Lembaga.
- A refetch never replaces a draft. Only "Muat ulang" does.

## Tests

- [ ] Two saves with one `version`: the second is 409 and writes nothing.
- [ ] Tab 1 saves: tab 2 shows the new list. An open form in tab 2 shows the banner and keeps draft and focus.
- [ ] An account change in one tab reloads the other open tabs.
- [ ] A hidden tab sends no request.
- [ ] For SSE: the tests at the end of both SSE references.
