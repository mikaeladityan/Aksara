import { toQuery } from "@aksara/web-core/bff";
import { safeRedirect } from "@aksara/web-core/safe-redirect";
import type { NoticeReason, RegisterReason } from "./schema.ts";

const MAX_TARGET = 500;

/**
 * Read the target through this each time: the URL is input of the browser (FS04). The Google flow keeps the target in
 * a cookie, and a browser drops a cookie that is too large. So a long target is the home page.
 */
export function redirectTarget(url: URL) {
  const target = safeRedirect(url.searchParams.get("redirect"), "/");
  return target.length > MAX_TARGET ? "/" : target;
}

/** The sign-in keeps the target. The home page needs no parameter. */
export function withRedirect(
  path: string,
  target: string,
  reason?: NoticeReason | RegisterReason,
): string {
  const query = toQuery({ reason, redirect: target === "/" ? undefined : target });
  return query ? `${path}?${query}` : path;
}
