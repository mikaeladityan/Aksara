import { ApiError } from "@aksara/web-core/api-error";
import { redirect } from "@sveltejs/kit";
import { withRedirect } from "#lib/features/auth/redirect.ts";
import { TENANT_NAMES } from "#lib/features/tenants/queries.ts";
import { broughtSession, readSidebar } from "#lib/server/session.ts";
import type { LayoutServerLoad } from "./$types";

/** UX only: it keeps strangers off the screens. Each handler and action checks again (FS01). */
export const load: LayoutServerLoad = async ({ locals, url, request, cookies, depends }) => {
  depends(TENANT_NAMES);
  const actor = await locals.actor();
  if (!actor) {
    // Nothing ended when nobody was signed in.
    const reason = broughtSession(request) ? "ended" : undefined;
    redirect(303, withRedirect("/login", url.pathname + url.search, reason));
  }
  const { id, name, email } = actor; // the id marks the cache of this person (FD05)
  // Without the list the switcher does not show, and the page still works (ui.md → States).
  const list = await locals.tenants().catch((cause: unknown) => {
    if (cause instanceof ApiError) return null;
    throw cause;
  });
  const active = list?.active;
  return {
    actor: { id, name, email },
    sidebar: readSidebar(cookies),
    tenants: (list?.items ?? [])
      .filter((tenant) => tenant.status === "open")
      .map((tenant) => ({ id: tenant.id, name: tenant.name })),
    active: active ? { id: active.id, permissions: active.permissions } : null,
  };
};
