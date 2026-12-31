import type { paths } from "@aksara/api-client";
import { log } from "@aksara/web-core/log";
import createClient from "openapi-fetch";
import { PORTAL_BFF_SECRET, API_URL } from "$app/env/private";

const TIMEOUT_MS = 10_000;
const USER_AGENT_LIMIT = 500;

/** `createApi` sends these, so no caller passes them. The contract lists them as parameters. */
type Supplied = "x-bff-secret" | "x-client-ip";
type WithoutSupplied<P> = P extends { header: infer H }
  ? Omit<P, "header"> &
      (keyof Omit<H, Supplied> extends never ? { header?: never } : { header: Omit<H, Supplied> })
  : P;
type ClientPaths = {
  [Path in keyof paths]: {
    [Method in keyof paths[Path]]: paths[Path][Method] extends { parameters: infer P }
      ? Omit<paths[Path][Method], "parameters"> & { parameters: WithoutSupplied<P> }
      : paths[Path][Method];
  };
};

/** A network failure becomes an answer, so every caller reads it through `unwrap` like any other. */
async function call(request: Request, requestId: string): Promise<Response> {
  try {
    return await fetch(new Request(request, { signal: AbortSignal.timeout(TIMEOUT_MS) }));
  } catch (cause) {
    const timeout = cause instanceof Error && cause.name === "TimeoutError";
    log("error", "no answer of the API", {
      requestId,
      cause: cause instanceof Error ? cause.name : "not an Error",
    });
    const code = timeout ? "timeout" : "service_unavailable";
    return Response.json({ code }, { status: timeout ? 504 : 503 });
  }
}

/** One client per request: it holds the token of one person (FA07). */
export function createApi({
  token,
  requestId,
  clientIp,
  userAgent,
}: {
  token?: string;
  requestId: string;
  /** Read at each call: it throws when the proxy setting is wrong, and a request without a call needs no address. */
  clientIp: () => string;
  userAgent: string | null;
}) {
  return createClient<ClientPaths>({
    baseUrl: API_URL,
    headers: {
      ...(token ? { authorization: `Bearer ${token}` } : {}),
      ...(userAgent ? { "user-agent": userAgent.slice(0, USER_AGENT_LIMIT) } : {}),
      "x-request-id": requestId,
      "x-bff-secret": PORTAL_BFF_SECRET,
    },
    // Outside `call`: a wrong proxy setting is our error, not a silent API.
    fetch: (request) => {
      request.headers.set("x-client-ip", clientIp());
      return call(request, requestId);
    },
  });
}

export type Api = ReturnType<typeof createApi>;
