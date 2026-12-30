# Admin accounts — UI

App: `apps/admin-web` (ADR 0005). Design rules: `docs/DESIGN.md`. Feature code:
`src/lib/features/accounts/` with `components/` (ADR 0007). The organization screens are in
[admin-organization](../admin-organization/ui.md). A Role is a "Jabatan" and reads "<Divisi> · <Posisi>".

## Screens

| Route | Purpose (floorplan) | Permission checked in the BFF | Actions (permission) |
|---|---|---|---|
| `/accounts` | Accounts list with search and filters (list) | `admin_accounts:read` | "Akun baru" (`admin_accounts:write`) |
| `/accounts/[id]` | Identity, Jabatan, status, lock, last sign-in, live sessions (object page) | `admin_accounts:read` | edit, move, suspend, reactivate, unlock, reset password, reset MFA, end sessions (`admin_accounts:write`) |

Navigation group "Platform": "Akun admin" (`admin_accounts:read`) and "Organisasi" (`admin_org:read`).

## Screen flow

```mermaid
flowchart LR
  A["/accounts"] -- "Akun baru" --> SA["Sheet: Akun baru"]
  SA -- "Simpan" --> AD["/accounts/[id]"]
  A -- "Detail" --> AD
  AD -- "Ubah" --> SE["Sheet: Ubah nama dan email"]
```

## Wireframes

### Accounts list

```wireframe
Sidebar @sidebar | Akun admin @primary | + Akun baru @primary
Cari nama atau email | Status | Jabatan
Table @table
Sebelumnya | Berikutnya @muted
```

### Account detail

```wireframe
Sidebar @sidebar | Nama akun @primary | Status badge
Identitas: nama, email, dibuat, login terakhir | Jabatan dan Divisi | Ubah @muted
Keamanan: kunci, MFA, sesi aktif, ganti password tertunda
Buka kunci @muted | Reset password @muted | Reset MFA @muted | Akhiri semua sesi @muted | Tangguhkan @danger
```

### Reason dialog

```wireframe
Tangguhkan akun <nama>?
Akibat: semua sesi berakhir dan akun tidak bisa masuk
Alasan (wajib)
Batal @muted | Tangguhkan @danger
```

## Elements

| Screen | Element | Data or endpoint | Permission | AC |
|---|---|---|---|---|
| `/accounts` | table, filters | `GET /admin/accounts` | `admin_accounts:read` | AC6 |
| `/accounts` | create sheet | `POST /admin/accounts` | `admin_accounts:write` | AC1 |
| `/accounts/[id]` | detail cards | `GET /admin/accounts/{id}` | `admin_accounts:read` | – |
| `/accounts/[id]` | edit sheet | `PATCH /admin/accounts/{id}` | `admin_accounts:write` | – |
| `/accounts/[id]` | reason dialogs | `POST /admin/accounts/{id}/role`, `/suspend`, `/reactivate`, `/unlock`, `/password-reset`, `/mfa-reset`, `/sessions/revoke` | `admin_accounts:write` | AC3, AC5, AC24, AC25 |
| selectors | Jabatan combobox | `GET /admin/roles/options` (`ids` for the label of a filter in the URL) | reference `role` (BR25) | AC8, AC11 |

## Permission matrix

| Element | No key | Read only | Write | Write, Super Admin target and an actor without the flag | Own row |
|---|---|---|---|---|---|
| List and detail | 403 page | shown | shown | shown | shown |
| Create, edit, reason actions | hidden | hidden | shown | hidden, with the text below | hidden, with the text "Ini akun Anda sendiri. Ubah lewat Akun saya." |
| A system Jabatan in a selector | hidden | hidden | shown to a Super Admin actor only | hidden | hidden |

On a Super Admin target and an actor without the flag, the page says "Akun Super Admin. Hanya Super
Admin yang bisa mengubahnya." Hidden actions are UX only. The API decides (FS01).

The page cannot know that another target holds keys that the actor lacks: the answer of the API holds no key list. The actions
then show, and the 403 `permission_not_held` gives "Akun ini memegang izin yang tidak Anda miliki."

## List state

The list is `paged`, 20 rows (FD04; owner, 2026-12-30).

**Pager.** The API gives a next cursor only. "Berikutnya" adds a history entry. "Sebelumnya" goes back in the history, so it shows
the page that the user saw. A shared link or a reload in the middle has no page before it: the button is then "Halaman pertama".

| URL param | Control | Default |
|---|---|---|
| `status` | select | all |
| `role_id` | combobox filter; only the id is in the URL | all |
| `sort`, `dir`, `cursor`, `limit` | table header, pager | `name`, `asc`, none, 20 |

The search text is never in the URL (FS11). It stays in component state and travels in a POST body to
`/bff/*`. A reload drops it and keeps the filters. Under 3 letters or digits, the box sends nothing
and shows "Ketik minimal 3 huruf atau angka". Above 100 characters it shows "Maksimal 100 karakter".

## Forms

| Form | Fields | Server errors |
|---|---|---|
| create account (sheet) | `name`, `email`, `role_id`, `password`; the button "Buat acak" fills a strong temporary password and shows it | 409 `email_taken` → `email`; 409 `inactive` and 403 `permission_not_held` → `role_id` |
| edit account (sheet) | `name`, `email`; holds `version` | 409 `email_taken` → `email`; 409 `stale_version` → form message with "Muat ulang" (BR24) |
| reason dialog | `reason`; plus `role_id` and `version` for a move, `password` for a reset | 409 → dialog message; `invalid_state` and `stale_version` also show "Muat ulang" (BR23) |

- After a create or a password reset, a dialog shows the temporary password once, with "Salin": the operator hands it over by another
  channel (DS-M02). It is the value that the operator typed; no answer of the API holds it.
- An open edit sheet reads the record every 60 seconds while the tab is visible. A new `version` shows the banner of DS-M09 (FD11).
- A 422 goes to its field. A changed sheet asks "Buang perubahan?" before it closes.
- A no-op save shows "Tidak ada perubahan." instead of the success toast (BR19).

## Messages

| Code | Text |
|---|---|
| `stale_version` | "Data ini sudah diubah orang lain. Muat ulang untuk melihat data terbaru." |
| `invalid_state` | "Status data sudah berubah. Muat ulang lalu coba lagi." |
| `last_super_admin` | "Harus ada minimal satu Super Admin aktif." |
| `permission_not_held` | "Anda tidak memegang izin ini." |
| `missing_prerequisite` | "Izin Ubah memerlukan izin Lihat." |
| 504 `timeout` on a search | "Pencarian terlalu luas. Coba kata kunci yang lebih spesifik." |

## Version and stale data (BR20, BR24)

1. A form reads its `version` once, when it opens. A refetch does not change it.
2. On 409 `stale_version` the draft stays, the page data refetches, and the message shows above the
   submit button with "Muat ulang". The message gets the focus.
3. Only "Muat ulang" replaces the held `version`. It fills the form with the latest row and moves the
   focus to the first field.

## BFF behavior

- Each `/bff/*` route and each form action checks the session and the permission key (FS01).
- A read is a TanStack Query. A mutation is a form action that then invalidates the related list and
  detail queries only (FD05).
- When `/admin/me` says `password_reset_required`, every route except `/account` redirects there. A
  403 `password_change_required` does the same.
- Password fields are never prefilled, and no answer holds a password.

## States

| Screen | Loading | Empty | Error | No permission |
|---|---|---|---|---|
| lists | skeleton rows | empty state with the create action when allowed; a filtered list offers "Hapus filter" | table area with "Coba lagi" | 403 page |
| details | skeleton | 404 page | error view with retry | 403 page |
| sheets, dialogs | submit button disabled with a spinner | – | message above the submit button | not rendered |
