# Lembaga — UI

App: `apps/portal-web` (ADR 0005). Design rules: `docs/DESIGN.md`. Feature code: the new feature `tenants` in `apps/portal-web`.
Status of every item: implemented (stage 1).

## Screen flow

A person with an active Lembaga starts at `/lembaga`. Everybody else starts at `/`.

```mermaid
flowchart LR
  home["/ Beranda"] -->|"Buat Lembaga"| create["Sheet: Buat Lembaga"]
  create -->|"Buat"| tenant["/lembaga"]
  home -->|"Buka"| tenant
  home -->|"Lihat undangan"| invite["/invitations/[id]"]
  invite -->|"Terima"| tenant
  invite -->|"Tolak"| home
  tenant -->|"Anggota"| members["/lembaga/members"]
  members -->|"Undang anggota"| send["Sheet: Undang anggota"]
  members -->|"Ubah peran"| roles["Sheet: Ubah peran"]
  tenant -->|"Tutup Lembaga"| close{{"Dialog: Tutup Lembaga"}}
  close -->|"Tutup Lembaga"| home
```

The topbar holds the Lembaga switcher on every signed-in page. A switch opens `/lembaga`.

## Screens

| Route | Purpose | Floorplan | Checked in the BFF | Actions (permission) |
|---|---|---|---|---|
| `/` | Own Lembaga, own invitations | List | authenticated | create, open, reopen (Pemilik) |
| `/invitations/[id]` | One own invitation | Object page | authenticated | accept, decline |
| `/lembaga` | Profile of the active Lembaga and the own roles | Object page | membership | edit (`tenants:write`), close (`tenants:close`), leave |
| `/lembaga/members` | Tabs "Anggota" and "Undangan" | List | `members:read` | invite, change roles, remove, send again, withdraw (`members:write`) |

Sidebar group "Lembaga", only with an active Lembaga: "Profil Lembaga", and "Anggota" with `members:read`. "Beranda" is always there.

## Elements

### Home `/`

```wireframe
Sidebar @sidebar | Selamat datang, Budi | Buat Lembaga @primary
Undangan untuk Anda: Pengajar di Bimbel Cerdas, sisa 5 hari | Lihat undangan
Lembaga Anda
Bimbel Cerdas, Bimbel, Kota Surabaya, Pemilik | Buka
Bimbel Lama, ditutup, akan dihapus 30 Januari 2027 | Buka kembali @muted
```

| Element | Data shown (names) | Action → endpoint | Permission | AC |
|---|---|---|---|---|
| Invitations | `tenant_name`, `roles`, `expires_at` | `GET /portal/me/invitations`; open → `/invitations/[id]` | authenticated | AC5 |
| Own Lembaga | `name`, `kind`, `city`, `roles`, `status`, `delete_after` | `GET /portal/me/tenants` | authenticated | AC13 |
| Open | – | `PUT /portal/me/active-tenant` | member | AC13 |
| Reopen (dialog) | – | `POST /portal/me/tenants/{id}/reopen` | Pemilik of it | AC15 |
| Create sheet | `name`, `kind`, `city_code` | `POST /portal/tenants`; choices → `GET /portal/regions/options` | authenticated | AC1–AC3 |

### Invitation `/invitations/[id]`

```wireframe
Kembali @muted
Bimbel Cerdas | Belum diperiksa Tim Aksara @muted
Jenis, kota, diundang oleh, peran, berlaku sampai
Alert: terima hanya jika Anda mengenal pengundangnya
Tolak @muted | Terima undangan @primary
```

| Element | Data shown (names) | Action → endpoint | Permission | AC |
|---|---|---|---|---|
| Facts | `tenant_name`, `kind`, `city`, `inviter_name`, `roles`, `expires_at` | `GET /portal/me/invitations/{id}` | the invited email | AC6 |
| Accept | – | `POST /portal/me/invitations/{id}/accept` | the invited email | AC7, AC8 |
| Decline | – | `POST /portal/me/invitations/{id}/decline` | the invited email | AC18 |

### Profile `/lembaga`

```wireframe
Sidebar @sidebar | Bimbel Cerdas | Ubah @muted | Tutup Lembaga @danger
Jenis, kota, dibuat, Belum diperiksa Tim Aksara
Peran Anda: Pemilik
Keluar dari Lembaga @muted
```

| Element | Data shown (names) | Action → endpoint | Permission | AC |
|---|---|---|---|---|
| Facts | `name`, `kind`, `city`, `created_at`, own `roles` | `GET /portal/tenant` | membership | AC7 |
| Edit sheet | `name`, `kind`, `city_code`, `version` | `PATCH /portal/tenant` | `tenants:write` | AC17 |
| Close dialog | the typed name, `reason` | `POST /portal/tenant/close` | `tenants:close` | AC14 |
| Leave dialog | – | `POST /portal/tenant/leave` | membership | AC10 |

### Members `/lembaga/members`

```wireframe
Sidebar @sidebar | Anggota | Undang anggota @primary
Tab Anggota | Tab Undangan
Peran | Hapus filter @muted
Table @table
Sebelumnya | Berikutnya @muted
```

| Element | Data shown (names) | Action → endpoint | Permission | AC |
|---|---|---|---|---|
| Members table | `name`, `email`, `roles`, `joined_at` | `GET /portal/tenant/members` | `members:read` | AC7 |
| Change roles (sheet) | `roles`, `reason`, `version` | `PUT /portal/tenant/members/{id}/roles` | `members:write`; Pemilik and Admin Lembaga need `members:admin` | AC9, AC22 |
| Remove (reason dialog) | `reason` | `POST /portal/tenant/members/{id}/remove` | as above | AC12, AC21 |
| Invitations table | `email`, `roles`, `inviter_name`, `expires_at` | `GET /portal/tenant/invitations` | `members:read` | AC4 |
| Invite (sheet) | `email`, `roles` | `POST /portal/tenant/invitations` | as above | AC4, AC11, AC20 |
| Send again | – | `POST /portal/tenant/invitations/{id}/resend` | as above | AC11 |
| Withdraw (dialog) | – | `POST /portal/tenant/invitations/{id}/withdraw` | as above | AC18 |

### Shell

| Element | Data shown (names) | Action → endpoint | Permission | AC |
|---|---|---|---|---|
| Switcher | own open Lembaga, the active one | `GET /portal/me/tenants`, `PUT /portal/me/active-tenant` | member | AC13 |
| Sidebar | `active`, `permissions` | `GET /portal/me/tenants` | authenticated | AC7 |

## Permission matrix

| Action (permission) | Pemilik | Admin Lembaga | Operator | Pengajar | Pengawas | No member |
|---|---|---|---|---|---|---|
| open the Lembaga, see the profile, leave | allow | allow | allow | allow | allow | deny |
| edit the profile (`tenants:write`) | allow | allow | deny | deny | deny | deny |
| read members and invitations (`members:read`) | allow | allow | deny | deny | deny | deny |
| invite, change, or remove Operator, Pengajar, Pengawas (`members:write`) | allow | allow | deny | deny | deny | deny |
| the same for Pemilik and Admin Lembaga (`members:admin`) | allow | deny | deny | deny | deny | deny |
| close and reopen (`tenants:close`) | allow | deny | deny | deny | deny | deny |

A row with a Pemilik or an Admin Lembaga shows no action to an Admin Lembaga. The own row shows "Ini akun Anda sendiri." and no removal; a person leaves on `/lembaga`.

## List loading mode (user decision, FD04)

| Screen | Mode | Page size | `staleTime` | Decided |
|---|---|---|---|---|
| members | paged | 20 | 30 s | 2026-12-31, by user |
| invitations | paged | 20 | 30 s | 2026-12-31, by user (the tab of the same screen) |

The lists on `/` are short and complete: at most 100 Lembaga and 100 invitations.

## List state in the URL (FD04)

| URL param | Control | Default |
|---|---|---|
| `tab` | tabs | `members` |
| `role` | select | all |
| `cursor` | pager | none |

The members are in the order of joining, and the invitations in the order of their end. A cursor holds the last sort value, so an order by name would put a name into the URL (FS11).
There is no search in stage 1. A name or an email never goes into the URL (FS11).

## Forms

| Form | Server errors mapped |
|---|---|
| create | 409 `owner_limit` → form message; 422 → fields |
| edit | 409 `stale_version` → form message with "Muat ulang" |
| invite | 409 `already_member`, `already_invited` → `email`; 429 `invitation_limit` → form message with the wait; 403 → `roles` |
| change roles, remove, leave | 409 `last_owner`, `owner_limit`, `stale_version` → form message |
| close | 422 `name_mismatch` → the name field |

Under each field "Alasan": "Jangan tulis nama atau email." An `@` in a reason gives the field error "Hapus email dari alasan."

## Messages

| Code | Text |
|---|---|
| `owner_limit` | "Satu akun bisa menjadi Pemilik di paling banyak 3 Lembaga." |
| `last_owner` | "Lembaga harus punya minimal satu Pemilik. Beri peran Pemilik ke anggota lain dulu." |
| `already_member` | "Email ini sudah menjadi anggota." |
| `already_invited` | "Email ini sudah punya undangan. Kirim ulang dari tab Undangan." |
| `invitation_limit` | "Batas 20 undangan per hari tercapai. Coba lagi <waktu>." |
| `invitation_ended` | "Undangan ini sudah tidak berlaku. Minta undangan baru ke pengundang." |
| `tenant_changed` | "Anda sudah berpindah Lembaga di tab lain. Muat ulang halaman ini." |
| `stale_version` | "Data ini sudah berubah. Muat ulang untuk mengambil yang terbaru." |
| `name_mismatch` | "Nama yang diketik tidak sama dengan nama Lembaga." |
| `not_a_member`, `no_active_tenant` | "Lembaga ini sudah tidak bisa Anda buka." Then `/` opens |

Dialog texts of `/lembaga`:

- Close: "Anggota tidak bisa membuka Lembaga ini dan undangan yang masih terbuka berakhir. Pemilik bisa membukanya kembali selama 30 hari, lalu Lembaga dihapus."
- Leave: "Anda tidak bisa membuka Lembaga ini lagi sampai diundang kembali."
- After an edit: "Profil Lembaga disimpan."

Texts of `/lembaga/members`:

- Row actions: "Ubah peran", "Hapus", "Kirim ulang", "Tarik". Their dialogs repeat the full words: "Hapus anggota", "Tarik undangan".
- "Ubah peran" with the same roles: "Peran belum diubah." at the roles, and no request.
- The wait of `invitation_limit` is in minutes below one hour, else in whole hours, rounded up.
- An error of a row button shows above the table. The page scrolls to it and gives it the focus.
- Results: "Undangan dikirim.", "Undangan dikirim ulang.", "Undangan ditarik.", "Peran disimpan.", "Anggota dihapus."
- A lost answer of an invite: "Status pengiriman belum pasti", with "Kirim Ulang" and "Periksa Data" (DS-M07).
- `idempotency_key_reused` (the email or the roles changed after a lost answer): the same title, "Undangan pertama mungkin sudah terkirim. Periksa daftar undangan.", and "Periksa Data" only.

## Live updates

No screen needs a channel. A switch, a leave, a close, and a change of the own roles tell the other tabs (`live-updates`, tab sync), which load again.

## States

Every screen: a skeleton of its own layout on the first load, after 1 second (DS-M04). A failed load shows "Data belum bisa dimuat." with "Coba lagi" in the region that
failed, and the shell stays. A 5xx has the shared text (FS06).

| Screen | Empty | Load failed | No permission |
|---|---|---|---|
| `/` | "Belum ada Lembaga." with "Buat Lembaga". Without an invitation, that region does not show | per region: invitations, Lembaga | – (every signed-in person) |
| `/invitations/[id]` | – | the error view with "Coba lagi" | an ended or a foreign invitation: "Undangan ini sudah tidak berlaku." with "Ke beranda" |
| `/lembaga` | without an active Lembaga: leads to `/` | the error view with "Coba lagi" | no longer a member: leads to `/` with the text of `not_a_member` |
| `/lembaga/members`, tab "Anggota" | never empty; with one person also "Undang orang lain untuk membantu." A filter without a match: "Tidak ada anggota yang cocok." with "Hapus filter" | the table region, also for 504 | without `members:read`: the 403 page, and no item in the sidebar |
| `/lembaga/members`, tab "Undangan" | "Belum ada undangan." with "Undang anggota" | the table region, also for 504 | the same |
| Switcher in the topbar | not shown without a Lembaga | the name of the app, and the page still works | – |
| City choice in a form (hint of the search: "Cari kota atau kabupaten") | "Tidak ada kota yang cocok." | "Daftar kota belum bisa dimuat." with "Coba lagi"; the form stays | – |
