import { ApiError, unwrap } from "@aksara/web-core/api-error";
import { fail, redirect } from "@sveltejs/kit";
import { message, superValidate } from "sveltekit-superforms";
import { zod4 } from "sveltekit-superforms/adapters";
import type { z } from "zod";
import { INVALID_CREDENTIALS, NOTICES, publicTexts } from "#lib/features/auth/messages.ts";
import { redirectTarget } from "#lib/features/auth/redirect.ts";
import { loginForm, noticeReason } from "#lib/features/auth/schema.ts";
import { failForm, type FormMessage } from "#lib/server/form.ts";
import { clearGoogleSteps, writeSession } from "#lib/server/session.ts";
import { signInTarget } from "#lib/server/sign-in-target.ts";
import type { Actions, PageServerLoad } from "./$types";

export const load: PageServerLoad = async (event) => {
  if (await event.locals.actor()) redirect(303, redirectTarget(event.url));
  const reason = noticeReason.parse(event.url.searchParams.get("reason") ?? undefined);
  return {
    form: await superValidate<z.infer<typeof loginForm>, FormMessage>(zod4(loginForm)),
    notice: reason ? NOTICES[reason] : null,
  };
};

export const actions = {
  default: async (event) => {
    const form = await superValidate<z.infer<typeof loginForm>, FormMessage>(
      event,
      zod4(loginForm),
    );
    const { email, password } = form.data;
    form.data.password = ""; // never send it back
    if (!form.valid) return fail(400, { form });

    let answer;
    try {
      answer = unwrap(
        await event.locals.api.POST("/portal/auth/login", { body: { email, password } }),
      );
    } catch (cause) {
      // One text for both: it must not tell which field is wrong.
      if (cause instanceof ApiError && (cause.status === 401 || cause.status === 422)) {
        return message(form, { type: "error", text: INVALID_CREDENTIALS }, { status: 401 });
      }
      return failForm(form, cause, event.locals.requestId, { text: publicTexts(cause) });
    }

    writeSession(event.cookies, answer.token, new Date(answer.expires_at));
    clearGoogleSteps(event.cookies);
    redirect(303, await signInTarget(event, answer.token, redirectTarget(event.url)));
  },
} satisfies Actions;
