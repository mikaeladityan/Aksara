import { unwrap } from "@aksara/web-core/api-error";
import { log } from "@aksara/web-core/log";
import { redirect } from "@sveltejs/kit";
import { GOOGLE_ORIGIN } from "$app/env/private";
import { redirectTarget, withRedirect } from "#lib/features/auth/redirect.ts";
import { writeGoogleFlow } from "#lib/server/session.ts";
import type { Actions, PageServerLoad } from "./$types";

// No page: the button on /login and /register posts here.
export const load: PageServerLoad = () => redirect(303, "/login");

export const actions = {
  default: async (event) => {
    const target = redirectTarget(event.url);
    if (await event.locals.actor()) redirect(303, target);
    const allowed = new URL(GOOGLE_ORIGIN).origin;
    const failed = withRedirect("/login", target, "google_failed");

    let flow;
    try {
      flow = unwrap(await event.locals.api.POST("/portal/auth/google/start"));
    } catch {
      redirect(303, failed); // `createApi` and the API log the cause
    }
    // The browser goes only where the CSP lets it go.
    if (URL.parse(flow.authorization_url)?.origin !== allowed) {
      log("error", "the Google address is not the allowed one", {
        requestId: event.locals.requestId,
      });
      redirect(303, failed);
    }
    writeGoogleFlow(event.cookies, { flow_token: flow.flow_token, redirect: target });
    redirect(303, flow.authorization_url, { external: [allowed] });
  },
} satisfies Actions;
