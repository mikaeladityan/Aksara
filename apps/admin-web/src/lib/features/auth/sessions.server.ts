import { unwrap } from "@aksara/web-core/api-error";
import type { RequestEvent } from "@sveltejs/kit";
import { requireActor } from "#lib/server/permission.ts";
import { deviceName } from "@aksara/web-core/device";

/** The own sessions. The raw user agent stays on the server (FD02). */
export async function listSessions(event: RequestEvent) {
  await requireActor(event);
  const { items } = unwrap(await event.locals.api.GET("/admin/me/sessions"));
  return {
    items: items.map(({ id, current, user_agent, ip, created_at, last_seen_at }) => ({
      id,
      current,
      device: deviceName(user_agent),
      ip: ip ?? null,
      created_at,
      last_seen_at,
    })),
  };
}

export type SessionRow = Awaited<ReturnType<typeof listSessions>>["items"][number];
