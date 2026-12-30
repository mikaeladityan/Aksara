export const GENERIC = "Terjadi kesalahan di server. Coba lagi.";

/** Known codes of the API and their text. An unknown code gets the generic text (FS06). */
const TEXT: Record<string, string> = {
  unauthorized: "Sesi Anda sudah berakhir. Masuk lagi.",
  forbidden: "Anda tidak punya izin untuk tindakan ini.",
  not_found: "Data tidak ditemukan.",
  stale_version: "Data ini sudah berubah. Muat ulang untuk melihat yang terbaru.",
  name_taken: "Nama ini sudah dipakai.",
  timeout: "Hasilnya belum pasti. Periksa datanya sebelum mencoba lagi.",
};

export type Detail = { path: string; message: string };

export class ApiError extends Error {
  constructor(
    readonly status: number,
    readonly code: string,
    readonly details: Detail[] = [],
  ) {
    super(status >= 500 && code !== "timeout" ? GENERIC : (TEXT[code] ?? "Permintaan ditolak."));
  }
}

type Result<T> = { data?: T; error?: unknown; response: Response };

/** The one place that reads an answer of the API: the data, or an ApiError (FD03). */
export function unwrap<T>({ data, error, response }: Result<T>): T {
  if (response.ok && data !== undefined) return data;
  const body = (error ?? {}) as { code?: string; details?: Detail[] }; // reason: typed by the contract, read defensively
  throw new ApiError(response.status, body.code ?? "unknown", body.details);
}
