import { unwrap } from "@aksara/web-core/api-error";
import { fail, redirect } from "@sveltejs/kit";
import { message, superValidate } from "sveltekit-superforms";
import { zod4 } from "sveltekit-superforms/adapters";
import type { z } from "zod";
import { CHECK_EMAIL, publicTexts, REGISTER_NOTICES } from "#lib/features/auth/messages.ts";
import { redirectTarget } from "#lib/features/auth/redirect.ts";
import { registerForm, registerReason } from "#lib/features/auth/schema.ts";
import { failForm, type FormMessage } from "#lib/server/form.ts";
import type { Actions, PageServerLoad } from "./$types";

export const load: PageServerLoad = async (event) => {
  if (await event.locals.actor()) redirect(303, redirectTarget(event.url));
  const reason = registerReason.parse(event.url.searchParams.get("reason") ?? undefined);
  return {
    form: await superValidate<z.infer<typeof registerForm>, FormMessage>(zod4(registerForm)),
    notice: reason ? REGISTER_NOTICES[reason] : null,
  };
};

/** The answer is the same for every email, so it tells nothing about an account (BR5, BR11). */
export const actions = {
  default: async (event) => {
    const form = await superValidate<z.infer<typeof registerForm>, FormMessage>(
      event,
      zod4(registerForm),
    );
    if (!form.valid) return fail(400, { form });
    try {
      const result = await event.locals.api.POST("/portal/auth/registrations", { body: form.data });
      // 202 with an empty body: only a refusal is read.
      if (!result.response.ok) unwrap(result);
    } catch (cause) {
      return failForm(form, cause, event.locals.requestId, { text: publicTexts(cause) });
    }
    return message(form, { type: "success", text: CHECK_EMAIL });
  },
} satisfies Actions;
