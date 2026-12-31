import { unwrap } from "@aksara/web-core/api-error";
import { deviceName } from "@aksara/web-core/device";
import type { RequestEvent } from "@sveltejs/kit";
import { requireActor } from "#lib/server/actor.ts";

/** The own sessions, with the fields of the table only. The raw user agent stays on the server (FD02). */
export async function listSessions(event: RequestEvent) {
  await requireActor(event);
  const { items } = unwrap(await event.locals.api.GET("/portal/me/sessions"));
  return {
    items: items.map(({ id, current, user_agent, ip, last_seen_at }) => ({
      id,
      current,
      device: deviceName(user_agent),
      ip: ip ?? null,
      last_seen_at,
    })),
  };
}

export type SessionRow = Awaited<ReturnType<typeof listSessions>>["items"][number];
