import createClient from "openapi-fetch";
import { ADMIN_BFF_SECRET, API_URL } from "$app/env/private";
import type { paths } from "#lib/generated/api-schema.ts";

const TIMEOUT_MS = 10_000;

/** One client per request: it holds the token of one person (FA07). */
export function createApi({
  token,
  requestId,
  clientIp,
}: {
  token?: string;
  requestId: string;
  clientIp: string;
}) {
  return createClient<paths>({
    baseUrl: API_URL,
    headers: {
      ...(token ? { authorization: `Bearer ${token}` } : {}),
      "x-request-id": requestId,
      "x-client-ip": clientIp,
      "x-bff-secret": ADMIN_BFF_SECRET,
    },
    fetch: (request) => fetch(new Request(request, { signal: AbortSignal.timeout(TIMEOUT_MS) })),
  });
}

export type Api = ReturnType<typeof createApi>;
