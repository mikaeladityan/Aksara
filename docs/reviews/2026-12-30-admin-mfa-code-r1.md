# Code review: admin MFA, round 1

Date: 2026-12-30 · Reviewer: Codex CLI `gpt-6-luna`, effort high, read-only · Commit: `f56ab8f`

| Finding | Disposition |
|---|---|
| Medium: no per-IP limit on the confirm and the renewal of recovery codes | accepted; fixed test-first |
| Own security gate: the audit row of an MFA reset has no before values (S14) | fixed test-first |

## Reviewer text

[Likely] Dua endpoint yang menerima kode MFA tidak menerapkan batas per-IP, padahal aturan S15 mensyaratkannya untuk endpoint OTP.

- **Medium** — [service/mfa.rs](../../apps/core-api/src/modules/admin/auth/service/mfa.rs) dan [service/mfa.rs](../../apps/core-api/src/modules/admin/auth/service/mfa.rs). `confirm_mfa` dan `renew_recovery_codes` hanya memakai penghitung gagal per akun. Setelah satu sesi dicuri, pemanggil dapat mengirim tebakan tanpa batas per-IP sampai akun terkunci; alamat IP yang sama juga tak dibatasi saat mencoba kode pada akun berbeda. Handler terkait tidak mengambil `ClientIp` ([handlers.rs](../../apps/core-api/src/modules/admin/auth/handlers.rs), [handlers.rs](../../apps/core-api/src/modules/admin/auth/handlers.rs)). **Fix:** teruskan IP ke kedua service dan panggil limiter MFA sebelum verifikasi; dokumentasikan `429` dan `503`.

Area lain yang diperiksa bersih: challenge bukan token sesi; guard enrollment dan reset sesi berlaku; kode TOTP serta recovery code hanya bisa dipakai sekali dalam transaksi; sukses MFA mereset penghitung akun; reset MFA mengunci akun, mencabut sesi, dan menulis audit dalam transaksi yang sama. Key rotation aman pada urutan rolling deployment yang didokumentasikan. Jalur password baru yang diperiksa memakai common-password check. Tidak menjalankan git atau test.

VERDICT: CHANGES REQUESTED