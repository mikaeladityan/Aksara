import { redirect } from "@sveltejs/kit";
import { clearGoogleSteps, clearSession } from "#lib/server/session.ts";
import type { Actions, PageServerLoad } from "./$types";

export const load: PageServerLoad = async () => redirect(303, "/");

/** A POST, never a link: a GET must not change anything (FF08). */
export const actions = {
  default: async (event) => {
    // The cookie goes away also when the API does not answer.
    await event.locals.api.POST("/portal/auth/logout").catch(() => null);
    clearSession(event.cookies);
    clearGoogleSteps(event.cookies);
    redirect(303, "/login");
  },
} satisfies Actions;
