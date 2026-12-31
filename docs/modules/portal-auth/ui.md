# Portal auth — UI

App: `apps/portal-web` (ADR 0005), port 5185. Design rules: `docs/DESIGN.md`. Name in the shell: Aksara Portal.
Feature code: `apps/portal-web/src/lib/features/auth/`. Status of every item: implemented.

## Screen flow

```mermaid
flowchart LR
  login["/login (entry)"] -->|Daftar| register["/register"]
  register -->|link in the mail| confirm["/register/confirm"]
  confirm -->|password saved| login
  login -->|Lupa password| forgot["/forgot-password"]
  forgot -->|link in the mail| reset["/reset-password"]
  reset -->|password saved| login
  login -->|Google, new or linked| home["/ or the redirect target"]
  login -->|Google does not own the email| register
  login -->|Google, email has an account| link["/login/link"]
  link -->|right password| home
  login -->|right password| home
  home -->|account menu| account["/account"]
```

## Screens

| Route | Purpose | Floorplan | Permission checked in the BFF | Actions | Status |
|---|---|---|---|---|---|
| `/login` | Password or Google | Sign-in | public | sign in, continue with Google | implemented |
| `/login/google/callback` | Return address of Google. No page: it redirects | – | public, needs the flow cookie | – | implemented |
| `/login/link` | Password once, to link Google | Sign-in | needs the link cookie | link, back to sign-in | implemented |
| `/register` | Name and email, or Google | Sign-in | public | register, continue with Google | implemented |
| `/register/confirm` | First password | Sign-in | needs the token of the mail | save | implemented |
| `/forgot-password` | Ask for a reset link | Sign-in | public | send | implemented |
| `/reset-password` | New password | Sign-in | needs the token of the mail | save | implemented |
| `/` | Empty home until the next module | Overview | authenticated | – | implemented |
| `/account` | Profile, password, own sessions | Object page | authenticated | change password, end a session | implemented |

## Elements

### Sign-in `/login`

```wireframe
AKSARA PORTAL @primary
Notice (session ended, account ready, password changed, Google cancelled) @muted
Masuk ke Aksara Portal
Lanjutkan dengan Google
atau @muted
Email (nama@email.com)
Password | Tampilkan @muted
Masuk @primary
Lupa password? @muted | Belum punya akun? Daftar @muted
```

| Element | Data shown (names) | Action → endpoint | Permission | AC |
|---|---|---|---|---|
| Sign-in form | – | `POST /portal/auth/login` | public | AC1, AC5, AC20 |
| Continue with Google | – | `POST /portal/auth/google/start`, then the page of Google | public | AC14 |
| Callback | – | `POST /portal/auth/google/finish` | public | AC14–AC18, AC23 |
| Notice | `reason` of the URL | – | public | AC6, AC23 |

### Link Google `/login/link`

```wireframe
AKSARA PORTAL @primary
Hubungkan Google
budi@example.test sudah punya akun Aksara. Masukkan password sekali untuk menghubungkannya.
Password | Tampilkan @muted
Hubungkan dan masuk @primary
Lupa password? @muted | Kembali ke halaman masuk @muted
```

| Element | Data shown (names) | Action → endpoint | Permission | AC |
|---|---|---|---|---|
| Link form | `email` from the answer of finish | `POST /portal/auth/google/link` | link cookie | AC17 |

### Register `/register`

```wireframe
AKSARA PORTAL @primary
Buat akun Aksara Portal
Lanjutkan dengan Google
atau @muted
Nama
Email (nama@email.com)
Daftar @primary
Sudah punya akun? Masuk @muted
```

| Element | Data shown (names) | Action → endpoint | Permission | AC |
|---|---|---|---|---|
| Register form | – | `POST /portal/auth/registrations` | public | AC1, AC4 |
| Result (same card) | the typed email, "Cek email Anda" | – | public | AC4 |

### Confirm `/register/confirm`

```wireframe
AKSARA PORTAL @primary
Satu langkah lagi
budi@example.test
Nama
Password (minimal 12 karakter) | Tampilkan @muted
Ulangi password
Simpan dan aktifkan akun @primary
```

| Element | Data shown (names) | Action → endpoint | Permission | AC |
|---|---|---|---|---|
| Page load | `email`, `name` | `POST /portal/auth/registrations/open` | token | AC2, AC3 |
| Password form | – | `POST /portal/auth/registrations/confirm` | token | AC1 |
| Dead link | "Tautan ini sudah tidak berlaku." | "Daftar lagi" → `/register` | – | AC2, AC3 |

### Forgot password `/forgot-password`

```wireframe
AKSARA PORTAL @primary
Lupa password
Kami kirim tautan ke email Anda jika akunnya ada.
Email (nama@email.com)
Kirim tautan @primary
Kembali ke halaman masuk @muted
```

| Element | Data shown (names) | Action → endpoint | Permission | AC |
|---|---|---|---|---|
| Form | – | `POST /portal/auth/password-resets` | public | AC9, AC19 |
| Result (same card) | "Cek email Anda" | – | public | AC9 |

### Reset password `/reset-password`

```wireframe
AKSARA PORTAL @primary
Buat password baru
Password baru (minimal 12 karakter) | Tampilkan @muted
Ulangi password baru
Simpan password @primary
```

| Element | Data shown (names) | Action → endpoint | Permission | AC |
|---|---|---|---|---|
| Page load | – | `POST /portal/auth/password-resets/open` | token | AC10 |
| Password form | – | `POST /portal/auth/password-resets/confirm` | token | AC11–AC13 |
| Dead link | "Tautan ini sudah tidak berlaku." | "Minta tautan baru" → `/forgot-password` | – | AC10 |

### Home `/`

```wireframe
Sidebar @sidebar | Beranda
Selamat datang, Budi
Fitur Lembaga dan kegiatan segera hadir di sini. @muted
```

| Element | Data shown (names) | Action → endpoint | Permission | AC |
|---|---|---|---|---|
| Shell, greeting | `name`, `email` | `GET /portal/me` | authenticated | AC1 |
| Sign out | – | `POST /portal/auth/logout` | authenticated | – |

### Account `/account`

```wireframe
Sidebar @sidebar | Akun saya
Nama, email, Google terhubung
Password | Ganti password @muted
Sesi aktif
Table @table
```

| Element | Data shown (names) | Action → endpoint | Permission | AC |
|---|---|---|---|---|
| Profile | `name`, `email`, `google_linked`, `has_password` | `GET /portal/me` | authenticated | AC13 |
| Password sheet | – | `POST /portal/me/password` | authenticated | AC21 |
| No password yet | "Buat password lewat Lupa password" | → `/forgot-password` | authenticated | AC13 |
| Session table | device, address, `last_seen_at`, current | `GET /portal/me/sessions`, `DELETE /portal/me/sessions/{id}` | authenticated | AC8 |

## Permission matrix

| Action | Visitor | Portal user |
|---|---|---|
| Sign-in, link, and register screens | allow | deny (redirect to the safe target or `/`) |
| Links from a mail | allow | allow |
| `/forgot-password` | allow | allow |
| `/`, `/account` | deny (redirect to `/login`) | allow |

## List state

The session table has at most 10 rows (BR10). It has no page, search, or URL state.

| URL param | On | Meaning |
|---|---|---|
| `redirect` | `/login` | Return page, through `safeRedirect` (FS04). The Google flow carries it in the flow cookie |
| `reason` | `/register` | Enum `google_confirm`; any other value is dropped |
| `reason` | `/login` | Enum `ended`, `confirmed`, `reset`, `google_cancelled`, `google_failed`, `google_unverified`, `google_other`, `link_expired`; any other value is dropped |
| `token` | the two mail pages | Token of the link |

The callback and the link page map each API answer to one `reason`:

| API answer | `reason` |
|---|---|
| Google returned `error` (the person cancelled) | `google_cancelled` |
| 503 `google_unavailable`, 429, any other failure | `google_failed` |
| 401 `google_flow_invalid`, no flow cookie (ended, or used once and opened again with Back) | `link_expired` |
| 422 `google_email_unverified` | `google_unverified` |
| 409 `google_other_identity` | `google_other` |
| 409 `google_confirm_email` | `google_confirm`, on `/register` |
| 401 `challenge_expired`, no link cookie | `link_expired` |
| a dead session | `ended` |
| 204 of registration confirm, 204 of reset confirm | `confirmed`, `reset` |

## Forms and messages

| Form | Server error | Text |
|---|---|---|
| sign-in, link | 401 `invalid_credentials` | "Email atau password salah. Setelah 5 kali salah, tunggu 15 menit atau pakai Lupa password." (link page: "Password salah." and the same second sentence). Always the full text, so it tells nothing about a lock |
| link | 401 `challenge_expired` | back to `/login`: "Waktu habis. Masuk lagi dengan Google." |
| any public form | 429 | "Terlalu banyak percobaan. Coba lagi dalam <n> menit." |
| any public form | 503 | "Layanan masuk sedang terganggu. Coba lagi sebentar lagi." |
| password forms | 422 `password_too_common` | the text of admin-auth, on the field |
| repeated password | form only | "Password tidak sama." |
| `reason=ended` | – | "Sesi Anda berakhir. Silakan masuk lagi." |
| `reason=confirmed` | – | "Akun Anda aktif. Silakan masuk." |
| `reason=reset` | – | "Password sudah diganti. Silakan masuk lagi." |
| `reason=google_cancelled` | – | "Masuk dengan Google dibatalkan." |
| `reason=google_failed` | – | "Google belum bisa dihubungi. Coba lagi, atau masuk dengan password." |
| `reason=google_unverified` | – | "Email akun Google ini belum terverifikasi." |
| `reason=google_other` | – | "Email ini terhubung ke akun Google lain. Masuk dengan password, atau buat password lewat Lupa password." |
| `reason=google_confirm` | – | "Email akun Google Anda perlu dikonfirmasi. Daftar di bawah dengan email itu, buka tautannya, lalu hubungkan Google saat masuk." |
| `reason=link_expired` | – | "Waktu habis. Masuk lagi dengan Google." |
| register and forgot result | – | "Cek email Anda. Belum masuk? Coba lagi setelah 1 menit.", with the button "Kirim ulang" that opens the form again with the typed email |
| error page 404 | – | "Halaman tidak ditemukan", "Periksa alamatnya, atau kembali ke beranda.", only the button "Ke beranda" |

## BFF behavior

- Cookies, all `__Host-`, `httpOnly`, `secure`, `SameSite=Lax`: `__Host-portal-session` (life of the session),
  `__Host-portal-google` (flow token and return page, 10 minutes), `__Host-portal-link` (link challenge, 10 minutes).
  The callback deletes the flow cookie before it calls the API. `Lax` is needed: Google returns with a top-level GET.
- The CSP adds `https://accounts.google.com` to `form-action`. Chromium also checks the redirect of a form.
- The two mail pages send `Referrer-Policy: strict-origin`: another request learns the address of the site, never the path or the token. Not
  `no-referrer`: it makes a form post send `Origin: null`, which SvelteKit refuses. Their load only reads (BR13).
- `/bff/preferences` refuses a request with a foreign `Origin`.
- The rest follows admin-auth → BFF behavior: client IP, actor once per request, 401 handling, cache clearing.

## States

| Screen | Loading | Empty | Error | No permission |
|---|---|---|---|---|
| public forms | button disabled with a spinner | – | form message | – |
| mail pages | – | – | dead link card, or the error view for 5xx | – |
| `/` | – | the text above | error view with retry | redirect to `/login` |
| `/account` | skeleton rows | – | section error with retry | redirect to `/login` |
