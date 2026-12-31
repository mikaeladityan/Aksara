import { unwrap, unwrapEmpty } from "@aksara/web-core/api-error";
import { fail, redirect } from "@sveltejs/kit";
import { setError, superValidate } from "sveltekit-superforms";
import { zod4 } from "sveltekit-superforms/adapters";
import type { z } from "zod";
import { hasCommonPassword, openLink } from "#lib/features/auth/link.server.ts";
import { COMMON_PASSWORD, publicTexts } from "#lib/features/auth/messages.ts";
import { confirmForm } from "#lib/features/auth/schema.ts";
import { failForm, type FormMessage } from "#lib/server/form.ts";
import type { Actions, PageServerLoad } from "./$types";

/** Reads only: a mail scanner can open the page (BR13). */
export const load: PageServerLoad = async (event) => {
  const draft = await openLink(event.url.searchParams.get("token"), async (token) =>
    unwrap(await event.locals.api.POST("/portal/auth/registrations/open", { body: { token } })),
  );
  const values = { name: draft?.name ?? "", password: "", repeat_password: "" };
  return {
    dead: !draft,
    email: draft?.email ?? "",
    form: await superValidate<z.infer<typeof confirmForm>, FormMessage>(values, zod4(confirmForm), {
      errors: false,
    }),
  };
};

export const actions = {
  default: async (event) => {
    const form = await superValidate<z.infer<typeof confirmForm>, FormMessage>(
      event,
      zod4(confirmForm),
    );
    const { name, password } = form.data;
    form.data.password = form.data.repeat_password = ""; // never send them back
    if (!form.valid) return fail(400, { form });
    const token = event.url.searchParams.get("token") ?? "";
    try {
      unwrapEmpty(
        await event.locals.api.POST("/portal/auth/registrations/confirm", {
          body: { token, name, password },
        }),
      );
    } catch (cause) {
      if (hasCommonPassword(cause)) {
        setError(form, "password", COMMON_PASSWORD);
        return fail(422, { form });
      }
      return failForm(form, cause, event.locals.requestId, { text: publicTexts(cause) });
    }
    redirect(303, "/login?reason=confirmed");
  },
} satisfies Actions;
