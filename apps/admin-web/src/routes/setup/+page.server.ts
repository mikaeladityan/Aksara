import { ApiError, unwrap, unwrapEmpty } from "@aksara/web-core/api-error";
import { fail, redirect } from "@sveltejs/kit";
import { superValidate } from "sveltekit-superforms";
import { zod4 } from "sveltekit-superforms/adapters";
import type { z } from "zod";
import { setupTexts } from "#lib/features/auth/messages.ts";
import { qrPath } from "#lib/features/auth/qr.server.ts";
import { redirectTarget, withRedirect } from "#lib/features/auth/redirect.ts";
import { codeForm, passwordForm } from "#lib/features/auth/schema.ts";
import { failForm, type FormMessage } from "#lib/server/form.ts";
import { requireActor } from "#lib/server/permission.ts";
import { dueStep } from "#lib/server/setup.ts";
import type { Actions, PageServerLoad } from "./$types";

export const load: PageServerLoad = async (event) => {
  const target = redirectTarget(event.url);
  const actor = await event.locals.actor();
  if (!actor) redirect(303, withRedirect("/login", target));
  const { id, email } = actor;
  const step = dueStep(actor);
  if (step === null) {
    // A POST without JavaScript runs this load too. A redirect would throw the recovery codes away.
    if (event.request.method === "GET") redirect(303, target);
    return { step: "done" as const, id, email, target };
  }
  if (step === "password") {
    const form = await superValidate<z.infer<typeof passwordForm>, FormMessage>(zod4(passwordForm));
    return { step, id, email, target, form };
  }
  const form = await superValidate<z.infer<typeof codeForm>, FormMessage>(zod4(codeForm));
  return { step, id, email, target, form };
};

export const actions = {
  password: async (event) => {
    await requireActor(event);
    const form = await superValidate<z.infer<typeof passwordForm>, FormMessage>(
      event,
      zod4(passwordForm),
    );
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
      return failForm(form, cause, event.locals.requestId, { text: setupTexts(cause) });
    }
    redirect(303, withRedirect("/setup", redirectTarget(event.url)));
  },

  enroll: async (event) => {
    await requireActor(event);
    try {
      const { secret, otpauth_uri } = unwrap(
        await event.locals.api.POST("/admin/me/mfa/enrollment"),
      );
      return { qr: qrPath(otpauth_uri), secret };
    } catch (cause) {
      if (!(cause instanceof ApiError) || cause.status === 401) throw cause;
      if (cause.code === "mfa_already_enrolled") {
        redirect(303, withRedirect("/setup", redirectTarget(event.url)));
      }
      const text = setupTexts(cause)[cause.code] ?? cause.message;
      return fail(cause.status, { enrollError: text });
    }
  },

  confirm: async (event) => {
    await requireActor(event);
    const form = await superValidate<z.infer<typeof codeForm>, FormMessage>(event, zod4(codeForm));
    if (!form.valid) return fail(400, { form });

    try {
      const { recovery_codes } = unwrap(
        await event.locals.api.POST("/admin/me/mfa/confirm", { body: { code: form.data.code } }),
      );
      return { form, recovery_codes };
    } catch (cause) {
      if (cause instanceof ApiError && cause.code === "mfa_already_enrolled") {
        redirect(303, withRedirect("/setup", redirectTarget(event.url)));
      }
      return failForm(form, cause, event.locals.requestId, { text: setupTexts(cause) });
    }
  },
} satisfies Actions;
