import { redirect } from "@sveltejs/kit";
import { loginQuery } from "#lib/query/bff.ts";
import type { LayoutServerLoad } from "./$types";

/** UX only: it keeps strangers off the screens. Each handler and action checks again (FS01). */
export const load: LayoutServerLoad = async ({ locals, url }) => {
  const actor = await locals.actor();
  if (!actor) redirect(303, `/login?${loginQuery(url)}`);
  return { actor: { id: actor.id, name: actor.name, permissions: actor.permissions } };
};
