import { ApiError, unwrapEmpty } from "@aksara/web-core/api-error";
import { fail } from "@sveltejs/kit";
import { message, superValidate } from "sveltekit-superforms";
import { zod4 } from "sveltekit-superforms/adapters";
import type { z } from "zod";
import { accountTexts } from "#lib/features/auth/messages.ts";
import { changePasswordForm, endSessionForm } from "#lib/features/auth/schema.ts";
import { requireActor } from "#lib/server/actor.ts";
import { failForm, type FormMessage } from "#lib/server/form.ts";
import type { Actions, PageServerLoad } from "./$types";

type Password = z.infer<typeof changePasswordForm>;

export const load: PageServerLoad = async ({ locals }) => {
  // The layout sends a stranger to the sign-in; here it only has no flags to show.
  const actor = await locals.actor();
  return {
    profile: {
      has_password: actor?.has_password ?? false,
      google_linked: actor?.google_linked ?? false,
    },
    passwordForm: await superValidate<Password, FormMessage>(zod4(changePasswordForm), {
      id: "password",
    }),
  };
};

export const actions = {
  password: async (event) => {
    await requireActor(event);
    const form = await superValidate<Password, FormMessage>(event, zod4(changePasswordForm), {
      id: "password",
    });
    const { current_password, new_password } = form.data;
    // No password goes back to the browser.
    form.data = { current_password: "", new_password: "", repeat_password: "" };
    if (!form.valid) return fail(400, { form });

    try {
      unwrapEmpty(
        await event.locals.api.POST("/portal/me/password", {
          body: { current_password, new_password },
        }),
      );
    } catch (cause) {
      return failForm(form, cause, event.locals.requestId, { text: accountTexts(cause) });
    }
    return message(form, {
      type: "success",
      text: "Password diganti. Sesi lain sudah berakhir.",
    });
  },

  endSession: async (event) => {
    await requireActor(event);
    const body = endSessionForm.safeParse(Object.fromEntries(await event.request.formData()));
    if (!body.success) return fail(400, {});

    try {
      unwrapEmpty(
        await event.locals.api.DELETE("/portal/me/sessions/{id}", {
          params: { path: { id: body.data.id } },
        }),
      );
    } catch (cause) {
      if (!(cause instanceof ApiError) || cause.status === 401) throw cause;
      // 404: it is gone already, which is what the person wanted.
      if (cause.status !== 404) return fail(cause.status, { endError: cause.message });
    }
    return { ended: true };
  },
} satisfies Actions;
