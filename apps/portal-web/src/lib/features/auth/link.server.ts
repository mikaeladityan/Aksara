import { ApiError } from "@aksara/web-core/api-error";

/** The API answers these for a used, expired, replaced, forged, or malformed token. */
const DEAD = new Set([400, 404, 422]);

/** Reads what a mail link stands for. Null when the link is dead; any other failure shows the error view. */
export async function openLink<T>(token: string | null, read: (token: string) => Promise<T>) {
  if (!token) return null;
  try {
    return await read(token);
  } catch (cause) {
    if (cause instanceof ApiError && DEAD.has(cause.status)) return null;
    throw cause;
  }
}

/** The API names the field `new_password` also on the link routes, so the code decides. */
export const hasCommonPassword = (cause: unknown) =>
  cause instanceof ApiError && cause.details.some(({ code }) => code === "password_too_common");
