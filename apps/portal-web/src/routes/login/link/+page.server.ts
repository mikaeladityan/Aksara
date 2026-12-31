import { ApiError, unwrap } from "@aksara/web-core/api-error";
import { fail, redirect } from "@sveltejs/kit";
import { message, superValidate } from "sveltekit-superforms";
import { zod4 } from "sveltekit-superforms/adapters";
import type { z } from "zod";
import { publicTexts, WRONG_LINK_PASSWORD } from "#lib/features/auth/messages.ts";
import { redirectTarget, withRedirect } from "#lib/features/auth/redirect.ts";
import { linkForm } from "#lib/features/auth/schema.ts";
import { failForm, type FormMessage } from "#lib/server/form.ts";
import { clearGoogleLink, readGoogleLink, writeSession } from "#lib/server/session.ts";
import { signInTarget } from "#lib/server/sign-in-target.ts";
import type { Actions, PageServerLoad } from "./$types";

export const load: PageServerLoad = async (event) => {
  const target = redirectTarget(event.url);
  if (await event.locals.actor()) redirect(303, target);
  const link = readGoogleLink(event.cookies);
  if (!link) redirect(303, withRedirect("/login", target, "link_expired"));
  return {
    email: link.email, // the challenge stays in the cookie (FD02)
    form: await superValidate<z.infer<typeof linkForm>, FormMessage>(zod4(linkForm)),
  };
};

export const actions = {
  default: async (event) => {
    const form = await superValidate<z.infer<typeof linkForm>, FormMessage>(event, zod4(linkForm));
    const { password } = form.data;
    form.data.password = ""; // never send it back
    const target = redirectTarget(event.url);
    const link = readGoogleLink(event.cookies);
    const expired = withRedirect("/login", target, "link_expired");
    if (!link) redirect(303, expired);
    if (!form.valid) return fail(400, { form });

    let session;
    try {
      session = unwrap(
        await event.locals.api.POST("/portal/auth/google/link", {
          body: { challenge_token: link.challenge_token, password },
        }),
      );
    } catch (cause) {
      const code = cause instanceof ApiError ? cause.code : "";
      if (code === "challenge_expired" || code === "google_other_identity") {
        clearGoogleLink(event.cookies);
        redirect(
          303,
          code === "challenge_expired" ? expired : withRedirect("/login", target, "google_other"),
        );
      }
      if (cause instanceof ApiError && (cause.status === 401 || cause.status === 422)) {
        return message(form, { type: "error", text: WRONG_LINK_PASSWORD }, { status: 401 });
      }
      return failForm(form, cause, event.locals.requestId, { text: publicTexts(cause) });
    }

    writeSession(event.cookies, session.token, new Date(session.expires_at));
    clearGoogleLink(event.cookies);
    redirect(303, await signInTarget(event, session.token, target));
  },
} satisfies Actions;
