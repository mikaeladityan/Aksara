# Code review: admin-accounts follow-up, round 1

Date: 2026-12-30 · Reviewer: Codex CLI `gpt-6-luna`, effort high, read-only · Commit: `6d810e9`

| Finding | Disposition |
|---|---|
| Medium: H08 accepts the gate of a helper below the handler | accepted; fixed test-first. A commented call does not count either |
| Low: two old notes in the README of admin-accounts | accepted; removed |

## Reviewer text

**Temuan**

- **Medium — H08 checker bisa lolos tanpa memeriksa guard handler yang diberi anotasi.** [check-backend-rules.ts](../../.agents/skills/backend-verify/scripts/check-backend-rules.ts) mengambil teks dari anotasi sampai anotasi berikutnya, lalu mencari `require` di seluruh blok. Skenario: handler beranotasi tanpa pemeriksaan izin diikuti helper tanpa anotasi yang memanggil `actor.require`; checker dapat menerima key handler berdasarkan guard helper. Pola sama berlaku untuk `require_reference`. **Perbaikan:** batasi pemeriksaan ke fungsi handler terkait, atau parse batas fungsi dengan parser Rust.

- **Low — README masih menyebut perilaku lama setelah implementasi.** [README.md](../../docs/modules/admin-accounts/README.md) menyatakan selector masih memakai list dan memerlukan `admin_org:read`; baris 155 mengklaim edit Account belum punya stale check. Keduanya sudah tidak sesuai dengan endpoint options dan version Account yang terimplementasi. **Perbaikan:** hapus atau perbarui catatan lama.

**Area bersih:** options memakai reference gate; hanya mengembalikan `id`, `label`, `hint`, mengecualikan baris tidak aktif dan Super Admin Position untuk aktor terbatas. Search membatasi input, meng-escape wildcard, dan query membatasi hasil 20; limiter 300 permintaan per aktor per menit. Update Account memeriksa izin sebelum versi, mengunci baris, memakai conditional update, serta melewatkan write dan audit untuk no-op. Migrasi menambah kolom default `1`, constraint, grant kolom, dan dapat dibalik; kompatibel dengan release berjalan. Tidak menemukan perubahan perilaku, pelebaran visibility, atau tes yang hilang pada split. OpenAPI dan generated operations memuat endpoint serta gates yang sesuai; Turbo input/output tercatat.

VERDICT: CHANGES REQUESTED.
