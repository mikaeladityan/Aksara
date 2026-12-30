import { error, redirect } from "@sveltejs/kit";

/** An answer of our own server. Anything else that fails is a lost network. */
export class BffError extends Error {
  constructor(
    readonly status: number,
    readonly code: string,
    message: string,
  ) {
    super(message);
  }
}

type Search = Record<string, string | undefined>;

/** `a=1&b=2`. A value that is not set is left out. */
export function toQuery(search: Search): string {
  const params = new URLSearchParams();
  for (const [key, value] of Object.entries(search)) if (value) params.set(key, value);
  return params.toString();
}

/**
 * The `queryFn` of a GET /bff/* endpoint. Everything that changes the answer is in `path` and `search`, so both belong
 * into the query key. `fetcher` is the `fetch` of a load function: it changes the way, not the answer.
 */
export function bffQuery<T>(
  path: string,
  { search = {}, fetcher = fetch }: { search?: Search; fetcher?: typeof fetch } = {},
) {
  return async ({ signal }: { signal: AbortSignal }): Promise<T> => {
    // `accept` makes SvelteKit answer an error as JSON.
    const response = await fetcher(`${path}?${toQuery(search)}`, {
      signal,
      headers: { accept: "application/json" },
    });
    if (response.ok) return response.json();
    const body = await response.json().catch(() => ({}));
    throw new BffError(
      response.status,
      body.code ?? "unknown",
      body.message ?? "Data belum bisa dimuat.",
    );
  };
}

/** The sign-in returns to this page. */
export const loginQuery = (url: URL) => toQuery({ redirect: url.pathname + url.search });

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
