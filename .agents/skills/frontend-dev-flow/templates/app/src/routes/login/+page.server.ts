import { redirect } from "@sveltejs/kit";
import { superValidate } from "sveltekit-superforms";
import { zod4 } from "sveltekit-superforms/adapters";
import { z } from "zod";
import { unwrap } from "#lib/server/api-error.ts";
import { failForm, type FormMessage } from "#lib/server/form.ts";
import { safeRedirect } from "#lib/server/safe-redirect.ts";
import { writeSession } from "#lib/server/session.ts";
import type { Actions, PageServerLoad } from "./$types";

const loginForm = z.object({
  email: z.email("Isi email yang benar."),
  password: z.string().min(1, "Isi kata sandi."),
});

export const load: PageServerLoad = async () => ({
  form: await superValidate<z.infer<typeof loginForm>, FormMessage>(zod4(loginForm)),
});

export const actions = {
  default: async (event) => {
    const form = await superValidate<z.infer<typeof loginForm>, FormMessage>(
      event,
      zod4(loginForm),
    );
    if (form.valid) {
      try {
        const { token, expires_at } = unwrap(
          await event.locals.api.POST("/admin/auth/login", { body: form.data }),
        );
        writeSession(event.cookies, token, new Date(expires_at));
      } catch (cause) {
        form.data.password = "";
        return failForm(form, cause, event.locals.requestId);
      }
      redirect(303, safeRedirect(event.url.searchParams.get("redirect")));
    }
    form.data.password = ""; // never send it back
    return { form };
  },
} satisfies Actions;
