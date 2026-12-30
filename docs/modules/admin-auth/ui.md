# Admin auth — UI

App: `apps/admin-web` (ADR 0005). Design rules: `docs/DESIGN.md`. Identity code stays in this app,
in `src/lib/server/` and `src/lib/features/auth/` (ADR 0007). Status: implemented.

## Screens

| Route | Purpose | Floorplan | Permission checked in the BFF | Actions |
|---|---|---|---|---|
| `/login` | Email and password. Notice from `?reason=ended` (BR24) | sign-in | public | sign in |
| `/login/mfa` | TOTP code or recovery code | sign-in | needs the challenge cookie | verify, back to sign-in |
| `/setup` | The forced steps of a new or reset Account: password, authenticator app, recovery codes | wizard | authenticated | save the password, confirm the code, continue, sign out |
| `/` | One shortcut per area that the actor may read | overview | authenticated | open an area |
| `/account` | Profile, password, recovery codes, own sessions | object page | authenticated | change password, renew codes, end a session |

## Screen flow

```mermaid
flowchart LR
    login["/login"] -->|MFA confirmed| mfa["/login/mfa"]
    login -->|password reset required or no MFA| setup["/setup"]
    mfa -->|password reset required| setup
    mfa --> home["/ or the redirect target"]
    setup -->|password changed, MFA confirmed, codes saved| home
```

## Wireframes

### Sign-in `/login`

```wireframe
AKSARA @primary
Notice "Sesi Anda berakhir. Silakan masuk lagi." @muted (only with ?reason=ended)
Masuk ke Aksara Admin
Email (nama@email.com) @muted
Password (Masukkan password) | Tampilkan @muted
Masuk @primary
Lupa password? Hubungi admin lain. @muted
```

### Code `/login/mfa`

```wireframe
AKSARA
Masukkan kode 6 digit dari aplikasi autentikator
Kode
Verifikasi @primary
Pakai kode pemulihan @muted | Kembali ke halaman masuk @muted
```

### Setup, step 1 `/setup`

```wireframe
AKSARA | Langkah 1 dari 3
Ganti password sementara Anda
Password sementara
Password baru (minimal 12 karakter)
Ulangi password baru
Keluar @muted | Simpan dan lanjut @primary
```

### Setup, step 2 `/setup`

```wireframe
AKSARA | Langkah 2 dari 3
Pasang aplikasi autentikator | Tampilkan kode QR
Pindai kode QR ini dengan aplikasi autentikator
Kode QR @table
Tidak bisa memindai? Tampilkan kunci @muted
Kode 6 digit
Keluar @muted | Aktifkan @primary
```

### Setup, step 3 `/setup`

```wireframe
AKSARA | Langkah 3 dari 3
Simpan 10 kode pemulihan ini. Kode hanya tampil sekali.
10 kode @table
Salin @muted | Unduh @muted
[ ] Saya sudah menyimpan kode ini
Lanjut ke Aksara Admin @primary
```

### Home `/`

```wireframe
Sidebar @sidebar | Beranda
Selamat datang, Budi
Akun admin | Organisasi
```

### Account `/account`

```wireframe
Sidebar @sidebar | Akun saya
Nama, email, Divisi, Jabatan
Password | Ganti password @muted
Kode pemulihan | Buat kode baru @muted
Sesi aktif
Table @table
```

## Elements

| Screen | Element | Data or endpoint | Notes |
|---|---|---|---|
| `/login` | sign-in form | `POST /admin/auth/login` | generic 401 message; the text "Lupa password? Hubungi admin lain." |
| `/login/mfa` | code form | `POST /admin/auth/mfa` | one field; a link switches to a recovery code |
| shell | actor name, sign out | `GET /admin/me`, `POST /admin/auth/logout` | sign-out clears the query cache |
| `/` | shortcut cards | `GET /admin/me` | "Akun saya" always; "Akun admin" and "Organisasi" by permission, when their pages exist |
| shell | theme, sidebar state | cookies `theme`, `sidebar`, written by `POST /bff/preferences` | the server renders both, so nothing jumps |
| `/setup` | password step | `POST /admin/me/password` | only while `password_reset_required`; the repeat field is checked in the form only |
| `/setup` | authenticator step | `POST /admin/me/mfa/enrollment`, `POST /admin/me/mfa/confirm` | the button "Tampilkan kode QR" makes the secret, because a page load must not change data. The QR code is drawn on our server as SVG; no outside service. After a reload the button makes a new secret |
| `/setup` | recovery step | answer of the confirm | shown once (DS-M02); "Lanjut" asks for the check mark first. After a reload the codes are gone: `/account` makes new ones |
| `/account` | password sheet | `POST /admin/me/password` | says that other sessions end |
| `/account` | recovery sheet | `POST /admin/me/mfa/recovery-codes` | needs a code of the app; the old codes stop working |
| `/account` | session table | `GET /admin/me/sessions`, `DELETE /admin/me/sessions/{id}` | at most 10 rows; marks the current session; ending one asks first (DS-M03) |

## Permission matrix

| Element | Not signed in | Password change or MFA due | Signed in |
|---|---|---|---|
| Public screens | open | redirect to `/setup` | redirect to the target or `/` |
| `/setup` | redirect to `/login` | open at the first step that is due | redirect to `/` |
| Other screens | redirect to `/login` | redirect to `/setup` | by permission key |

## URL state

| Param | On | Meaning |
|---|---|---|
| `redirect` | `/login`, `/login/mfa`, `/setup` | Return page, read through `safeRedirect`; default `/` |
| `reason` | `/login` | Enum `ended` (BR24) or `expired` (the 5 minutes of the code step are over); any other value is dropped |

The session table has no page, search, or URL state: it holds at most 10 rows (BR7).

## Forms and messages

| Form | Server error | Text |
|---|---|---|
| sign-in | 401 | "Email atau password salah." |
| sign-in, codes | 429 | "Terlalu banyak percobaan. Coba lagi dalam <n> menit." |
| sign-in, codes | 503 | "Layanan masuk sedang terganggu. Coba lagi sebentar lagi." |
| code at sign-in | 401 `invalid_code` | "Kode salah atau sudah dipakai. Tunggu kode berikutnya, lalu coba lagi." |
| code at sign-in | 401 `challenge_expired` | back to `/login`: "Waktu habis. Masukkan password lagi." |
| code in a session | 422 `invalid_code` | the same text on the field |
| new password | 422 `password_too_common` | "Password ini terlalu umum atau mirip nama dan email Anda." on the field |
| session list | load failed | "Sesi belum bisa dimuat." with "Coba lagi" |
| a sheet with a draft | close | "Buang perubahan?", "Isian yang belum disimpan akan hilang." |
| new password | 422 `same_password` | "Password baru harus berbeda." on the field |
| change password | 422 `wrong_password` | "Password sekarang salah." on the field |

## BFF behavior

- The session token lives in the cookie `__Host-admin-session` with the lifetime of the API expiry.
  The challenge lives in `__Host-admin-mfa` for 5 minutes. No token reaches browser code (FA02).
- The BFF takes the client IP from `event.getClientAddress()`; `ADDRESS_HEADER` and `XFF_DEPTH` make it right behind a proxy (BR13).
- `hooks.server.ts` loads the actor once per request. An API 401 clears the cookie.
- When the API does not answer, a page shows the error page. It never sends the user to `/login`: the session may be alive.
- The BFF forwards the `User-Agent` of the browser, because the session list shows it.
- A 401 of the sign-in and of the code step is a form message, never a session end.
- The TOTP secret and the recovery codes are in the answer of one form action. They never enter a URL, a log, or the query cache.
- Mutations are form actions. The own-session list is a TanStack Query read through `/bff/*`.
- Sign-out, a session end, and an account change clear the query cache.

## States

| Screen | Loading | Empty | Error | No permission |
|---|---|---|---|---|
| public forms | button disabled with a spinner | – | form message | – |
| `/` | – | – | route error view with retry | redirect to `/login` |
| `/setup` | button disabled with a spinner | – | form message | redirect to `/login` |
| `/account` | skeleton rows | – | section error with retry | redirect to `/login` |
