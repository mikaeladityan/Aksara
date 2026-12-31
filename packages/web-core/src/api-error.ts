import { property, stringProperty } from "./record.ts";

export const GENERIC = "Terjadi kesalahan di server. Coba lagi.";
export const NOT_FOUND = "Halaman tidak ditemukan";

/** The text of an error page by status, for an error without a text of its own. */
export const pageErrorText = (status: number) => (status === 404 ? NOT_FOUND : GENERIC);

/** Common codes of the API and their text. A feature maps its own codes (FS06). */
const TEXT: Record<string, string> = {
  unauthorized: "Sesi Anda sudah berakhir. Masuk lagi.",
  forbidden: "Anda tidak punya izin untuk tindakan ini.",
  not_found: "Data tidak ditemukan.",
  stale_version: "Data ini sudah berubah. Muat ulang untuk melihat yang terbaru.",
  timeout: "Hasilnya belum pasti. Periksa datanya sebelum mencoba lagi.",
  rate_limited: "Terlalu banyak percobaan. Coba lagi nanti.",
  service_unavailable: "Layanan sedang terganggu. Coba lagi sebentar lagi.",
  validation_failed: "Periksa isian Anda.",
};
/** Codes that keep their own text with a 5xx status. */
const SERVER_CODES = ["timeout", "service_unavailable"];

/** `code` is "" when the API sends none. `message` is English: a page never shows it. */
export type Detail = { path: string; code: string; message: string };

function message(status: number, code: string): string {
  if (status >= 500 && !SERVER_CODES.includes(code)) return GENERIC;
  return (Object.hasOwn(TEXT, code) ? TEXT[code] : undefined) ?? "Permintaan ditolak.";
}

export class ApiError extends Error {
  constructor(
    readonly status: number,
    readonly code: string,
    readonly details: Detail[] = [],
    readonly retryAfterSeconds?: number,
  ) {
    super(message(status, code));
  }
}

type Result<T> = { data?: T; error?: unknown; response: Response };

function details(body: unknown): Detail[] {
  const list = property(body, "details");
  if (!Array.isArray(list)) return [];
  return list.flatMap((item: unknown) => {
    const path = stringProperty(item, "path");
    const text = stringProperty(item, "message");
    const code = stringProperty(item, "code") ?? "";
    return path === undefined || text === undefined ? [] : [{ path, code, message: text }];
  });
}

/** The header of a 429 in seconds. A date or any other form is not used. */
function retryAfter(response: Response): number | undefined {
  const header = response.status === 429 ? response.headers.get("retry-after") : null;
  return header && /^[1-9]\d*$/.test(header) ? Number(header) : undefined;
}

function toApiError({ error, response }: Result<unknown>): ApiError {
  return new ApiError(
    response.status,
    stringProperty(error, "code") ?? "unknown",
    details(error),
    retryAfter(response),
  );
}

/** The one place that reads an answer of the API: the data, or an ApiError (FD03). */
export function unwrap<T>(result: Result<T>): T {
  if (result.response.ok && result.data !== undefined) return result.data;
  throw toApiError(result);
}

/** For an operation that answers 204 without a body. */
export function unwrapEmpty(result: Result<unknown>): void {
  if (result.response.status !== 204) throw toApiError(result);
}
