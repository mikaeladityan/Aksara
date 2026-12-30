# Code review: admin sign-in, round 1

Date: 2026-12-30 · Reviewer: Codex CLI `gpt-6-luna`, effort high, read-only · Commit: `35819fc`

| Finding | Disposition |
|---|---|
| Medium 1: an account change during /setup does not reach the other tabs | accepted |
| Medium 2: recovery codes get lost on a navigation inside the app | accepted; the coordinator had found it too |
| Low 3: no origin check on /bff/preferences | rejected. The running server answers 403 to a cross-site POST of `text/plain` and of no type (SvelteKit `is_csrf_forbidden`). JSON needs a preflight that the app never allows |
| Coordinator: /health fails without the proxy header; an effect copies form state; table cells out of line | accepted |

## Reviewer text

# Review kode dan keamanan — `35819fc`

[Certain] **3 temuan nyata**: dua sedang, satu rendah.

## Sedang

1. **Perubahan akun tidak diumumkan ke tab lain** (`FD05`)  
   [login action](`apps/admin-web/src/routes/login/+page.server.ts`), [layout tab](`apps/admin-web/src/routes/(app)/+layout.svelte`)

   Jika tab B masuk sebagai akun kedua yang perlu setup, action mengganti cookie sesi lalu membuka `/setup`. BroadcastChannel baru dibuat di layout `(app)`, jadi tab A tidak menerima perubahan selama tab B berada di setup. Tab A masih menampilkan data akun lama, tetapi action berikutnya memakai cookie akun baru. Akibatnya, operasi dapat diterapkan ke akun yang berbeda dari akun pada layar.

   **Perbaikan:** umumkan pergantian akun segera setelah login berhasil, termasuk sebelum membuka `/setup`; pastikan tab lain memuat ulang dan membersihkan cache.

2. **Kode pemulihan hilang saat navigasi internal** (`DS-M02`, `FD05`)  
   [peringatan unload](`apps/admin-web/src/lib/features/auth/components/recovery-codes.svelte`), [sheet menyimpan kode sampai ditutup](`apps/admin-web/src/lib/features/auth/components/recovery-sheet.svelte`)

   Setelah kode baru dibuat, kode lama sudah tidak berlaku. Peringatan hanya memakai `beforeunload`; klik tautan navigasi SvelteKit tidak memicu event itu. Pengguna dapat pindah halaman sebelum menyimpan kode, lalu kode baru hilang.

   **Perbaikan:** cegah navigasi internal saat kode belum dikonfirmasi tersimpan, atau simpan status kode sampai dialog konfirmasi selesai.

## Rendah

3. **Endpoint preferensi tidak memeriksa origin** (`FS07`)  
   [handler preferensi](`apps/admin-web/src/routes/bff/preferences/+server.ts`)

   Endpoint menerima POST tanpa validasi `Origin`. Situs lain pada subdomain HTTPS yang sama dapat mengirim POST `text/plain` berisi JSON; cookie `SameSite=Lax` tetap terkirim untuk request same-site, lalu server membaca body lewat `request.json()`. Dampak terbatas pada perubahan tema atau sidebar akun.

   **Perbaikan:** tolak POST bila origin tidak sama dengan origin aplikasi.

## Area bersih

[Certain] Session dan challenge memakai cookie `httpOnly`, `Secure`, `SameSite=Lax`, awalan `__Host-`; action dan BFF yang mengakses data terlindungi memeriksa sesi. Token dan challenge tidak masuk page data. Password dikosongkan sebelum hasil form dikirim kembali. User-Agent mentah tetap di server; respons sesi hanya mengirim nama perangkat. Redirect memakai `safeRedirect`. CSP mengaktifkan nonce dan membatasi sumber script, font, koneksi, serta form. Pesan 5xx memakai teks umum.

[Certain] Jalur 503/timeout mempertahankan sesi; 401 saat `GET /admin/me` menghapus cookie. IP diteruskan dari `event.getClientAddress()`, bukan header browser. TOTP key dan kode pemulihan dikirim lewat hasil action yang memang perlu menampilkannya; tidak terlihat masuk URL atau TanStack Query cache.

[Certain] Tes di diff mencakup guard tanpa sesi, pemetaan error, challenge, sesi lintas tab saat sign-out, dan konfirmasi simpan kode. Tes tidak mencakup pergantian akun saat tab kedua berada di `/setup`, atau navigasi internal ketika kode baru sedang tampil. Saya tidak menjalankan tes atau Git, sesuai batas review.

VERDICT: CHANGES REQUESTED
