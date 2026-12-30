# Admin organization — UI

App: `apps/admin-web`. Rules: `docs/DESIGN.md`. Approved pictures (owner, 2026-12-30): [chart and Jabatan](../../design/admin-org-chart.png),
[Posisi](../../design/admin-org-positions.png), [hak akses](../../design/admin-org-permissions.png). Everything here is implemented.

## Screen

| Route | Purpose | Key | URL state |
|---|---|---|---|
| `/organization` | Tab "Bagan": the chart | `admin_org:read` | `division=<id>` or `role=<id>` opens a sheet |
| `/organization?tab=positions` | Tab "Posisi": the ranked list | `admin_org:read` | `tab` |

Title "Organisasi", line "Susun Divisi, Posisi, dan Jabatan tim internal." The primary button follows the tab: "Divisi puncak", "Posisi baru".

## Tab Bagan

- Toolbar: search "Cari divisi, jabatan, atau akun" (without `admin_accounts:read`: "Cari divisi atau jabatan"), "Lipat semua" / "Buka semua", zoom −, value, + (50 to 100 %, steps of 10).
- The search filters the loaded tree at once from one character. The Account search asks the API from 3 letters on, 300 ms after the last key, through a POST body.
  A match keeps its parents in view and gets the warning outline. No match: "Tidak ada divisi, jabatan, atau akun yang cocok."
- A Division box: name, "<n> jabatan · <n> akun", the fold button, then its Jabatan by rank with the Account count. A system Jabatan has a lock icon.
- From 768 px the boxes are a chart with lines in a scroll area; below it they are an indented list. Both are nested lists for a screen reader.
- Below the chart: "Divisi tersembunyi (<n>)", folded, with "Tampilkan lagi" and "Hapus" per row. It shows only when there is one.
- Read-only: "Mode lihat. Anda bisa membuka divisi dan jabatan, tetapi tidak bisa mengubah struktur."

## Sheet Divisi

Title: the name. Line: the path "Direksi / Operasional".

| Section | Content |
|---|---|
| Profil divisi | "Nama" and "Induk" (combobox of the loaded tree without itself and its sub-Divisions; "Tanpa induk (divisi puncak)"), "Simpan" |
| Jabatan | the list; a click opens the sheet Jabatan. "Tambah jabatan": a combobox of the Posisi that the Division does not use yet; "Buat posisi “<teks>”" makes a new one first |
| Aksi | "Tambah sub-divisi" (sheet with "Nama"), "Sembunyikan" (reason dialog), "Hapus" (confirm). An action that OR3 or OR4 refuses is off, with its reason below |

## Sheet Jabatan

Title "<Divisi> · <Posisi>", line: the path.

| Section | Content |
|---|---|
| facts | Posisi, Pangkat ("–" for a system one), Akun, Lintas divisi |
| Hak akses | "<n> izin aktif" and one badge per module with a permission ("Akun admin 2/2"); without one: "Belum ada izin. Akun di jabatan ini belum bisa membuka modul apa pun."; "Atur hak akses", "Salin dari Jabatan…". A system Jabatan: "Akses penuh. Jabatan sistem memegang semua izin." |
| Akun di jabatan ini | with `admin_accounts:read`: the first 20 with "Detail", and "Lihat semua" to `/accounts?role_id=`; with `admin_accounts:write`: "Pindahkan akun ke sini" (a search by name or email, then the reason dialog of the move) |
| Aksi | "Hapus jabatan" (confirm). Off with an Account: "Jabatan hanya bisa dihapus bila tidak ada akun di dalamnya." |

## Dialog Hak akses

A dialog of at most 1000 px by 86 % of the height; full screen below 768 px. Only the module area scrolls. Title "Hak akses · <Divisi> · <Posisi>", line "Pilih modul, lalu
tentukan yang boleh dilakukan Jabatan ini. <n> akun terpengaruh, berlaku pada permintaan berikutnya."

| Part | Content |
|---|---|
| Toolbar | search "Cari modul atau izin…" (module names, permission names, and their lines), "<n> / <n> izin dipilih", "Salin dari Jabatan…" |
| Module menu (left; a horizontal list on a phone) | "Semua modul" and each module below its navigation group, with "<n> / <n>". A choice shows that module only |
| Module panel | name, one line, a radio group "Tidak ada", "Lihat", "Penuh", the count, and one card per permission |
| Permission card | checkbox, name, one line in plain words, "Baru" on an added one. The key text does not show |
| Footer | "Perubahan" with one chip per change ("+ Akun admin: Kelola akun", "− …"), or "Belum ada perubahan"; "Alasan"; "Batal", "Simpan hak akses" |

- The radio group is a short way to set the cards. A module with more than two permissions can hold a mix: then no level is active and the badge "Kustom" shows.
- A write permission also checks its read permission, and the footer says "Ditambahkan otomatis: Lihat akun". Removing a read permission that others need asks first and names them.
- A card that the actor may not add or remove is off, with "Anda tidak memegang izin ini". So is each level that needs it.
- The save button is off without a change. "Alasan" is required.
- The own Jabatan shows "Anda sedang mengubah jabatan Anda sendiri." A save that removes the own "Kelola organisasi" asks once more: "Anda akan kehilangan akses untuk mengubah halaman ini."
- "Salin dari Jabatan…" opens a combobox. The permissions of the source become the draft, with "Pilihan diganti dengan hak akses <nama>. Periksa ringkasannya, lalu simpan."
  Permissions that the actor lacks stay as they are, and a line says so.
- No match: "Tidak ada izin yang cocok" with "Ubah pencarian atau pilih Semua modul."
- There is no "select all" across modules: it gives too much by one click.

| Key | Name | Line |
|---|---|---|
| `admin_accounts:read` | Lihat akun | Daftar dan detail akun: jabatan, status, kunci, login terakhir, sesi aktif. |
| `admin_accounts:write` | Kelola akun | Tambah, ubah, pindah jabatan, tangguhkan, buka kunci, reset password dan MFA, akhiri sesi. |
| `admin_org:read` | Lihat organisasi | Bagan, urutan Posisi, dan hak akses tiap Jabatan. |
| `admin_org:write` | Kelola organisasi | Susun Divisi dan Posisi, buat atau hapus Jabatan, atur hak akses. |

## Tab Posisi

- One card "Urutan pangkat": rank, name, badge "Lintas divisi", "Dipakai <n> Jabatan", buttons "Naikkan <nama>", "Turunkan <nama>", "Ubah", "Hapus". System Posisi last, with the badge "Sistem" and no button.
- An up or down press changes the draft, announces "<nama> sekarang pangkat <n>", and keeps the focus on the button. "Simpan urutan" and "Batal" show only with a draft.
- "Posisi baru" and "Ubah": a sheet with "Nama" and the switch "Lintas divisi" ("Posisi ini bekerja untuk lebih dari satu divisi.").
- "Hapus" is off while a Jabatan uses the Posisi.

## Messages

| Code | Text |
|---|---|
| `division_cycle` | "Divisi tidak bisa dipindah ke bawah dirinya sendiri." (field "Induk") |
| `name_taken` | "Nama ini sudah dipakai." (field "Nama") |
| `role_exists` | "Jabatan ini sudah ada di divisi tersebut." |
| `has_children` | "Divisi ini masih punya sub-divisi aktif." |
| `has_accounts` | "Masih ada akun di jabatan divisi ini. Pindahkan akunnya dulu." |
| `in_use` | "Data ini masih dipakai, jadi belum bisa dihapus." |
| `inactive` | "Divisi ini tersembunyi. Tampilkan dulu divisinya." |
| `order_stale` | "Daftar posisi sudah berubah. Muat ulang lalu susun lagi." with "Muat ulang" |
| `limit_reached` | "Batas jumlah atau tingkat struktur sudah tercapai." |
| `system_record` | "Data sistem tidak bisa diubah." |
| `stale_version`, `invalid_state`, `permission_not_held`, `missing_prerequisite` | as in [admin-accounts](../admin-accounts/ui.md#messages) |

Toasts: "Divisi dibuat.", "Divisi disimpan.", "Divisi disembunyikan.", "Divisi ditampilkan.", "Divisi dihapus.", the same for Posisi and Jabatan, "Urutan disimpan.", "Hak akses disimpan.".

## Stale data

The chart and an open sheet read again every 60 seconds and after a change in another tab. A form keeps its draft (OR11) and shows the banner of DS-M09. A record that is gone closes to
"Data ini sudah dihapus."

## States

| Part | Loading | Empty | Error |
|---|---|---|---|
| chart | skeleton | "Belum ada divisi" / "Tambahkan divisi puncak untuk mulai menyusun bagan." with the button | "Bagan belum bisa dimuat." with "Coba lagi" |
| sheet Jabatan | skeleton in the sheet | "Belum ada akun di jabatan ini." | text with "Coba lagi" |
| Posisi | skeleton rows | "Belum ada posisi" with the button | "Data belum bisa dimuat." with "Coba lagi" |
