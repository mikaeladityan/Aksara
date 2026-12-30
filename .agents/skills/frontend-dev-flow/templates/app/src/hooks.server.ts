import type { Handle, HandleServerError } from "@sveltejs/kit/hooks";
import { z } from "zod";
import { createApi } from "#lib/server/api.ts";
import { ApiError, GENERIC, unwrap } from "#lib/server/api-error.ts";
import { log } from "#lib/server/log.ts";
import { readSession } from "#lib/server/session.ts";

const THEMES = ["light", "dark"];

export const handle: Handle = async ({ event, resolve }) => {
  const started = performance.now();
  event.locals.requestId = crypto.randomUUID();
  const token = readSession(event.cookies);
  event.locals.api = createApi({
    token,
    requestId: event.locals.requestId,
    clientIp: event.getClientAddress(),
  });

  let actor: Promise<App.Locals["actor"] extends () => infer R ? Awaited<R> : never> | undefined;
  event.locals.actor = () => {
    actor ??= token
      ? event.locals.api
          .GET("/admin/me")
          .then(unwrap, () => null)
          .catch(() => null)
      : Promise.resolve(null);
    return actor;
  };

  const theme = event.cookies.get("theme") ?? "";
  const response = await resolve(event, {
    // Only a known word goes into the page.
    transformPageChunk: ({ html }) => html.replace("%theme%", THEMES.includes(theme) ? theme : ""),
  });
  response.headers.set("x-content-type-options", "nosniff");
  response.headers.set("referrer-policy", "same-origin");
  // An SSE route sets its own value.
  if (!response.headers.has("cache-control")) response.headers.set("cache-control", "no-store");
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
