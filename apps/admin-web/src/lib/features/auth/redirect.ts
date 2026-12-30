import { toQuery } from "@aksara/web-core/bff";
import { safeRedirect } from "@aksara/web-core/safe-redirect";

/** Read the target through this each time: the URL is input of the browser (FS04). */
export const redirectTarget = (url: URL) => safeRedirect(url.searchParams.get("redirect"), "/");

/** A step of the sign-in keeps the target. The home page needs no parameter. */
export function withRedirect(path: string, target: string, reason?: "ended" | "expired"): string {
  const query = toQuery({ reason, redirect: target === "/" ? undefined : target });
  return query ? `${path}?${query}` : path;
}

/** A named form action replaces the query of the page, so it has to carry the target itself. */
export function actionUrl(name: string, target: string): string {
  const query = toQuery({ redirect: target === "/" ? undefined : target });
  return query ? `?/${name}&${query}` : `?/${name}`;
}
