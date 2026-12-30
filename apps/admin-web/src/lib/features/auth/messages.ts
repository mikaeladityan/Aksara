import { ApiError } from "@aksara/web-core/api-error";
import { formatRelativeMinutes } from "@aksara/web-core/format";

export const INVALID_CREDENTIALS = "Email atau password salah.";
export const INVALID_CODE =
  "Kode salah atau sudah dipakai. Tunggu kode berikutnya, lalu coba lagi.";
export const SESSION_ENDED = "Sesi Anda berakhir. Silakan masuk lagi.";
export const CHALLENGE_EXPIRED = "Waktu habis. Masukkan password lagi.";
const UNAVAILABLE = "Layanan masuk sedang terganggu. Coba lagi sebentar lagi.";

export const tooMany = (retryAfterSeconds: number | undefined) =>
  retryAfterSeconds === undefined
    ? "Terlalu banyak percobaan. Coba lagi nanti."
    : `Terlalu banyak percobaan. Coba lagi dalam ${formatRelativeMinutes(retryAfterSeconds)}.`;

/** Texts of the sign-in and the code step, by API code. A sign-in has no uncertain outcome. */
export const signInTexts = (cause: unknown): Record<string, string> => ({
  rate_limited: tooMany(cause instanceof ApiError ? cause.retryAfterSeconds : undefined),
  service_unavailable: UNAVAILABLE,
  timeout: UNAVAILABLE,
});

export const STALE_QR = "Kode QR sudah tidak berlaku. Tampilkan kode QR lagi.";

/** A change can have an unknown outcome, so a timeout keeps the common text (DS-M07). */
export const setupTexts = (cause: unknown): Record<string, string> => ({
  rate_limited: tooMany(cause instanceof ApiError ? cause.retryAfterSeconds : undefined),
  service_unavailable: UNAVAILABLE,
  wrong_password: "Password sementara salah.",
  password_too_common: "Password ini terlalu umum atau mirip nama dan email Anda.",
  same_password: "Password baru harus berbeda.",
  invalid_code: INVALID_CODE,
  mfa_not_started: STALE_QR,
});

export const accountTexts = (cause: unknown): Record<string, string> => ({
  ...setupTexts(cause),
  wrong_password: "Password sekarang salah.",
});
