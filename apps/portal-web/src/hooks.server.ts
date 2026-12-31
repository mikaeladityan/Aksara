import { ApiError, pageErrorText, GENERIC, unwrap } from "@aksara/web-core/api-error";
import { log } from "@aksara/web-core/log";
import type { RequestEvent } from "@sveltejs/kit";
import type { Handle, HandleServerError } from "@sveltejs/kit/hooks";
import { z } from "zod";
import { type Api, createApi } from "#lib/server/api.ts";
import type { Actor } from "#lib/server/actor.ts";
import { clearSession, readSession, readTheme } from "#lib/server/session.ts";

/** Only a 401 ends the session. Every other failure shows the error page, and the person stays signed in. */
async function loadActor(event: RequestEvent, api: Api): Promise<Actor | null> {
  try {
    return unwrap(await api.GET("/portal/me"));
  } catch (cause) {
    if (!(cause instanceof ApiError) || cause.status !== 401) throw cause;
    clearSession(event.cookies);
    return null;
  }
}

/**
 * The URL of these pages holds the token of a mail link, so a request carries the origin only. `no-referrer` would
 * also turn the `Origin` of a form post into `null`, and the server then refuses the post.
 */
const ORIGIN_ONLY = new Set(["/register/confirm", "/reset-password"]);

export const handle: Handle = async ({ event, resolve }) => {
  const started = performance.now();
  event.locals.requestId = crypto.randomUUID();
  const token = readSession(event.cookies);
  const api = createApi({
    token,
    requestId: event.locals.requestId,
    clientIp: () => event.getClientAddress(),
    userAgent: event.request.headers.get("user-agent"),
  });
  event.locals.api = api;

  let actor: Promise<Actor | null> | undefined;
  event.locals.actor = () => (actor ??= token ? loadActor(event, api) : Promise.resolve(null));

  const theme = readTheme(event.cookies);
  const response = await resolve(event, {
    transformPageChunk: ({ html }) => html.replace("%theme%", theme),
  });
  response.headers.set("x-content-type-options", "nosniff");
  response.headers.set(
    "referrer-policy",
    ORIGIN_ONLY.has(event.route.id ?? "") ? "strict-origin" : "same-origin",
  );
  response.headers.set("cache-control", "no-store");
  log("info", "request finished", {
    requestId: event.locals.requestId,
    method: event.request.method,
    route: event.route.id ?? "unmatched", // the pattern, never the path (FS11)
    status: response.status,
    latencyMs: Math.round(performance.now() - started),
  });
  return response;
};

/** Every thrown error passes here: a load, an action, and a /bff/* handler. It decides status and text (FD03, FS06). */
export const handleError: HandleServerError = ({ kind, error, event }) => {
  const { requestId } = event.locals;
  // SvelteKit writes its own errors in English.
  if (kind === "framework") return { message: pageErrorText(error.status), requestId };
  if (kind !== "unknown") return { requestId };
  if (error instanceof ApiError)
    return { status: error.status, code: error.code, message: error.message, requestId };
  if (error instanceof z.ZodError)
    return { status: 400, code: "bad_request", message: "Permintaan tidak valid.", requestId };
  log("error", "unexpected error", {
    requestId,
    route: event.route.id,
    stack: error instanceof Error ? error.stack : "not an Error",
  });
  return { status: 500, code: "internal", message: GENERIC, requestId };
};
