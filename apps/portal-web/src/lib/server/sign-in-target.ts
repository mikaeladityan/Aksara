import { unwrap } from "@aksara/web-core/api-error";
import type { RequestEvent } from "@sveltejs/kit";
import { TENANT_HOME } from "#lib/navigation.ts";
import type { TenantList } from "#lib/server/actor.ts";
import { createApi } from "#lib/server/api.ts";

export const startPage = (active: TenantList["active"], home: string) => (active ? home : "/");

/**
 * Where a sign-in goes. `asked` is the safe redirect target, "/" without one. `token` is the new session: the client of
 * this request was made before it. A failed call never stops a sign-in.
 */
export async function signInTarget(event: RequestEvent, token: string, asked: string) {
  if (asked !== "/") return asked;
  const api = createApi({
    token,
    requestId: event.locals.requestId,
    clientIp: () => event.getClientAddress(),
    userAgent: event.request.headers.get("user-agent"),
  });
  try {
    const { active } = unwrap(await api.GET("/portal/me/tenants"));
    return startPage(active, TENANT_HOME);
  } catch {
    return "/";
  }
}
