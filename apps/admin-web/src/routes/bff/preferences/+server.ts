import { ApiError } from "@aksara/web-core/api-error";
import { z } from "zod";
import { requireActor } from "#lib/server/permission.ts";
import { writePreferences } from "#lib/server/session.ts";
import type { RequestHandler } from "./$types";

const preferences = z.object({
  theme: z.enum(["light", "dark", "system"]).optional(),
  sidebar: z.enum(["open", "collapsed"]).optional(),
});

export const POST: RequestHandler = async (event) => {
  await requireActor(event);
  // SvelteKit checks the origin of a form post only, not of a JSON post (FS07).
  if (event.request.headers.get("origin") !== event.url.origin) {
    throw new ApiError(403, "forbidden");
  }
  const body = preferences.safeParse(await event.request.json().catch(() => null));
  if (!body.success) throw new ApiError(400, "bad_request");
  writePreferences(event.cookies, body.data);
  return new Response(null, { status: 204 });
};
