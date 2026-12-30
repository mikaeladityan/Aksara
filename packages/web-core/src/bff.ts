import { stringProperty } from "./record.ts";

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

type Options = { fetcher?: typeof fetch };
type Signal = { signal: AbortSignal };

/** Reads an answer of a /bff/* endpoint: the data, or a BffError. */
async function read<T>(response: Response): Promise<T> {
  if (response.ok) return response.json();
  const body: unknown = await response.json().catch(() => null);
  throw new BffError(
    response.status,
    stringProperty(body, "code") ?? "unknown",
    stringProperty(body, "message") ?? "Data belum bisa dimuat.",
  );
}

// `accept` makes SvelteKit answer an error as JSON.
const ACCEPT = { accept: "application/json" };

/**
 * The `queryFn` of a GET /bff/* endpoint. Everything that changes the answer is in `path` and `search`, so both belong
 * into the query key. `fetcher` is the `fetch` of a load function: it changes the way, not the answer.
 */
export function bffQuery<T>(
  path: string,
  { search = {}, fetcher = fetch }: Options & { search?: Search } = {},
) {
  return async ({ signal }: Signal): Promise<T> =>
    read<T>(await fetcher(`${path}?${toQuery(search)}`, { signal, headers: ACCEPT }));
}

/** As `bffQuery`, for a read whose input must stay out of the URL, such as a search for a name (FS11). */
export function bffPost<T>(path: string, body: object, { fetcher = fetch }: Options = {}) {
  return async ({ signal }: Signal): Promise<T> =>
    read<T>(
      await fetcher(path, {
        method: "POST",
        signal,
        headers: { ...ACCEPT, "content-type": "application/json" },
        body: JSON.stringify(body),
      }),
    );
}
