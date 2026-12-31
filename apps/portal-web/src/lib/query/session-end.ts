import { BffError, toQuery } from "@aksara/web-core/bff";
import { error, redirect } from "@sveltejs/kit";

/** The sign-in says why it shows and returns to this page. */
export const loginQuery = (url: URL) =>
  toQuery({ reason: "ended", redirect: url.pathname + url.search });

/**
 * For the query that fills a page, in +page.ts: a dead session goes to the sign-in, a refused or missing page
 * shows the error page. For a secondary panel use `.catch(() => {})`: the panel shows its own error state.
 */
export function pageError(url: URL) {
  return (cause: unknown): never => {
    if (!(cause instanceof BffError)) throw cause;
    if (cause.status === 401) redirect(303, `/login?${loginQuery(url)}`);
    error(cause.status, { message: cause.message, code: cause.code });
  };
}

/** For a list: only a refusal ends the page. Every other failure shows in the table area, with "Coba lagi". */
export function listError(url: URL) {
  return (cause: unknown): void => {
    if (cause instanceof BffError && (cause.status === 401 || cause.status === 403)) {
      pageError(url)(cause);
    }
  };
}
