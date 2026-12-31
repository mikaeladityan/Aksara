import { redirect } from "@sveltejs/kit";
import { withRedirect } from "#lib/features/auth/redirect.ts";
import { broughtSession } from "#lib/server/session.ts";
import type { LayoutServerLoad } from "./$types";

/** UX only: it keeps strangers off the screens. Each handler and action checks again (FS01). */
export const load: LayoutServerLoad = async ({ locals, url, request }) => {
  const actor = await locals.actor();
  if (!actor) {
    // Nothing ended when nobody was signed in.
    const reason = broughtSession(request) ? "ended" : undefined;
    redirect(303, withRedirect("/login", url.pathname + url.search, reason));
  }
  return { actor: { name: actor.name, email: actor.email } };
};
