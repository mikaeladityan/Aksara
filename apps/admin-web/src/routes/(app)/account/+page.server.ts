import { ApiError, unwrap, unwrapEmpty } from "@aksara/web-core/api-error";
import { fail } from "@sveltejs/kit";
import { message, superValidate } from "sveltekit-superforms";
import { zod4 } from "sveltekit-superforms/adapters";
import type { z } from "zod";
import { accountTexts } from "#lib/features/auth/messages.ts";
import { changePasswordForm, codeForm, endSessionForm } from "#lib/features/auth/schema.ts";
import { failForm, type FormMessage } from "#lib/server/form.ts";
import { requireActor } from "#lib/server/permission.ts";
import type { Actions, PageServerLoad } from "./$types";

type Password = z.infer<typeof changePasswordForm>;
type Code = z.infer<typeof codeForm>;

export const load: PageServerLoad = async () => ({
  passwordForm: await superValidate<Password, FormMessage>(zod4(changePasswordForm), {
    id: "password",
  }),
  recoveryForm: await superValidate<Code, FormMessage>(zod4(codeForm), { id: "recovery" }),
});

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
        await event.locals.api.POST("/admin/me/password", {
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

  recovery: async (event) => {
    await requireActor(event);
    const form = await superValidate<Code, FormMessage>(event, zod4(codeForm), { id: "recovery" });
    if (!form.valid) return fail(400, { form });

    try {
      const { recovery_codes } = unwrap(
        await event.locals.api.POST("/admin/me/mfa/recovery-codes", {
          body: { code: form.data.code },
        }),
      );
      return { form, recovery_codes };
    } catch (cause) {
      return failForm(form, cause, event.locals.requestId, { text: accountTexts(cause) });
    }
  },

  endSession: async (event) => {
    await requireActor(event);
    const body = endSessionForm.safeParse(Object.fromEntries(await event.request.formData()));
    if (!body.success) return fail(400, {});

    try {
      unwrapEmpty(
        await event.locals.api.DELETE("/admin/me/sessions/{id}", {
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
