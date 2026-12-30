import { redirect } from "@sveltejs/kit";
import { withRedirect } from "#lib/features/auth/redirect.ts";
import { broughtSession, readSidebar } from "#lib/server/session.ts";
import { dueStep } from "#lib/server/setup.ts";
import type { LayoutServerLoad } from "./$types";

/** UX only: it keeps strangers off the screens. Each handler and action checks again (FS01). */
export const load: LayoutServerLoad = async ({ locals, url, request, cookies }) => {
  const target = url.pathname + url.search;
  const actor = await locals.actor();
  if (!actor) {
    // Nothing ended when nobody was signed in (BR24).
    const reason = broughtSession(request) ? "ended" : undefined;
    redirect(303, withRedirect("/login", target, reason));
  }
  if (dueStep(actor)) redirect(303, withRedirect("/setup", target));
  const { id, name, email, division, position, role, permissions, references } = actor;
  return {
    actor: {
      id,
      name,
      email,
      division: division.name,
      position: position.name,
      // The permission dialog warns about the own Role.
      role_id: role.id,
      permissions,
      references,
    },
    sidebar: readSidebar(cookies),
  };
};
