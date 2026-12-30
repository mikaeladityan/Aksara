import { ApiError, unwrap } from "@aksara/web-core/api-error";
import { fail, redirect } from "@sveltejs/kit";
import { setError, superValidate } from "sveltekit-superforms";
import { zod4 } from "sveltekit-superforms/adapters";
import type { z } from "zod";
import { INVALID_CODE, signInTexts } from "#lib/features/auth/messages.ts";
import { redirectTarget, withRedirect } from "#lib/features/auth/redirect.ts";
import { codeForm } from "#lib/features/auth/schema.ts";
import { failForm, type FormMessage } from "#lib/server/form.ts";
import { clearChallenge, readChallenge, writeSession } from "#lib/server/session.ts";
import { dueStep } from "#lib/server/setup.ts";
import type { Actions, PageServerLoad } from "./$types";

export const load: PageServerLoad = async (event) => {
  const target = redirectTarget(event.url);
  const actor = await event.locals.actor();
  if (actor) redirect(303, dueStep(actor) ? withRedirect("/setup", target) : target);
  const back = withRedirect("/login", target);
  if (!readChallenge(event.cookies)) redirect(303, back);
  return {
    form: await superValidate<z.infer<typeof codeForm>, FormMessage>(zod4(codeForm)),
    back,
  };
};

export const actions = {
  default: async (event) => {
    const form = await superValidate<z.infer<typeof codeForm>, FormMessage>(event, zod4(codeForm));
    if (!form.valid) return fail(400, { form });

    const target = redirectTarget(event.url);
    const challenge = readChallenge(event.cookies);
    if (!challenge) redirect(303, withRedirect("/login", target, "expired"));

    let answer;
    try {
      answer = unwrap(
        await event.locals.api.POST("/admin/auth/mfa", {
          body: { challenge_token: challenge, code: form.data.code },
        }),
      );
    } catch (cause) {
      if (cause instanceof ApiError && cause.code === "challenge_expired") {
        clearChallenge(event.cookies);
        redirect(303, withRedirect("/login", target, "expired"));
      }
      if (cause instanceof ApiError && cause.code === "invalid_code" && cause.status === 401) {
        form.data.code = "";
        return setError(form, "code", INVALID_CODE, { status: 401 });
      }
      return failForm(form, cause, event.locals.requestId, {
        text: signInTexts(cause),
        keep401: true,
      });
    }

    writeSession(event.cookies, answer.token, new Date(answer.expires_at));
    clearChallenge(event.cookies);
    redirect(303, target);
  },
} satisfies Actions;
