import { ApiError } from "@aksara/web-core/api-error";
import { formatRelativeMinutes } from "@aksara/web-core/format";
import type { NoticeReason, RegisterReason } from "./schema.ts";

// Always the full text: it tells nothing about a lock.
const LOCK_HINT = "Setelah 5 kali salah, tunggu 15 menit atau pakai Lupa password.";
export const INVALID_CREDENTIALS = `Email atau password salah. ${LOCK_HINT}`;
export const WRONG_LINK_PASSWORD = `Password salah. ${LOCK_HINT}`;
export const CHECK_EMAIL = "Cek email Anda. Belum masuk? Coba lagi setelah 1 menit.";
export const COMMON_PASSWORD = "Password ini terlalu umum atau mirip nama dan email Anda.";
const UNAVAILABLE = "Layanan masuk sedang terganggu. Coba lagi sebentar lagi.";

const tooMany = (retryAfterSeconds: number | undefined) =>
  retryAfterSeconds === undefined
    ? "Terlalu banyak percobaan. Coba lagi nanti."
    : `Terlalu banyak percobaan. Coba lagi dalam ${formatRelativeMinutes(retryAfterSeconds)}.`;

/** Texts of every public form, by API code. A public request has no uncertain outcome. */
export const publicTexts = (cause: unknown): Record<string, string> => ({
  rate_limited: tooMany(cause instanceof ApiError ? cause.retryAfterSeconds : undefined),
  service_unavailable: UNAVAILABLE,
  timeout: UNAVAILABLE,
});

/** A change can have an unknown outcome, so a timeout keeps the common text (DS-M07). */
export const accountTexts = (cause: unknown): Record<string, string> => ({
  rate_limited: tooMany(cause instanceof ApiError ? cause.retryAfterSeconds : undefined),
  service_unavailable: UNAVAILABLE,
  wrong_password: "Password sekarang salah.",
  password_too_common: COMMON_PASSWORD,
  same_password: "Password baru harus berbeda.",
  no_password: "Akun ini belum punya password. Buat password lewat Lupa password.",
});

export const NOTICES: Record<NoticeReason, { tone: "info" | "success"; text: string }> = {
  ended: { tone: "info", text: "Sesi Anda berakhir. Silakan masuk lagi." },
  confirmed: { tone: "success", text: "Akun Anda aktif. Silakan masuk." },
  reset: { tone: "success", text: "Password sudah diganti. Silakan masuk lagi." },
  google_cancelled: { tone: "info", text: "Masuk dengan Google dibatalkan." },
  google_failed: {
    tone: "info",
    text: "Google belum bisa dihubungi. Coba lagi, atau masuk dengan password.",
  },
  google_unverified: { tone: "info", text: "Email akun Google ini belum terverifikasi." },
  google_other: {
    tone: "info",
    text: "Email ini terhubung ke akun Google lain. Masuk dengan password, atau buat password lewat Lupa password.",
  },
  link_expired: { tone: "info", text: "Waktu habis. Masuk lagi dengan Google." },
};

export const REGISTER_NOTICES: Record<RegisterReason, { tone: "info"; text: string }> = {
  google_confirm: {
    tone: "info",
    text: "Email akun Google Anda perlu dikonfirmasi. Daftar di bawah dengan email itu, buka tautannya, lalu hubungkan Google saat masuk.",
  },
};
