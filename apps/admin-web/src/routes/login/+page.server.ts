import { ApiError, unwrap } from "@aksara/web-core/api-error";
import { fail, redirect } from "@sveltejs/kit";
import { message, superValidate } from "sveltekit-superforms";
import { zod4 } from "sveltekit-superforms/adapters";
import { z } from "zod";
import {
  CHALLENGE_EXPIRED,
  INVALID_CREDENTIALS,
  SESSION_ENDED,
  signInTexts,
} from "#lib/features/auth/messages.ts";
import { redirectTarget, withRedirect } from "#lib/features/auth/redirect.ts";
import { loginForm } from "#lib/features/auth/schema.ts";
import { failForm, type FormMessage } from "#lib/server/form.ts";
import { clearChallenge, writeChallenge, writeSession } from "#lib/server/session.ts";
import { dueStep } from "#lib/server/setup.ts";
import type { Actions, PageServerLoad } from "./$types";

const NOTICE = { ended: SESSION_ENDED, expired: CHALLENGE_EXPIRED };
const reasonParam = z.enum(["ended", "expired"]).optional().catch(undefined);

export const load: PageServerLoad = async (event) => {
  const target = redirectTarget(event.url);
  const actor = await event.locals.actor();
  if (actor) redirect(303, dueStep(actor) ? withRedirect("/setup", target) : target);
  const reason = reasonParam.parse(event.url.searchParams.get("reason") ?? undefined);
  return {
    form: await superValidate<z.infer<typeof loginForm>, FormMessage>(zod4(loginForm)),
    notice: reason ? NOTICE[reason] : null,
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

    const target = redirectTarget(event.url);
    let answer;
    try {
      answer = unwrap(
        await event.locals.api.POST("/admin/auth/login", { body: { email, password } }),
      );
    } catch (cause) {
      // One text for both: it must not tell which field is wrong.
      if (cause instanceof ApiError && (cause.status === 401 || cause.status === 422)) {
        return message(form, { type: "error", text: INVALID_CREDENTIALS }, { status: 401 });
      }
      return failForm(form, cause, event.locals.requestId, { text: signInTexts(cause) });
    }

    const expiresAt = new Date(answer.expires_at);
    if (answer.status === "authenticated") {
      writeSession(event.cookies, answer.token, expiresAt);
      clearChallenge(event.cookies);
      redirect(303, withRedirect("/setup", target));
    }
    writeChallenge(event.cookies, answer.challenge_token, expiresAt);
    redirect(303, withRedirect("/login/mfa", target));
  },
} satisfies Actions;
