import { fail } from "@sveltejs/kit";
import { message, superValidate } from "sveltekit-superforms";
import { zod4 } from "sveltekit-superforms/adapters";
import type { z } from "zod";
import { actionFailure } from "#lib/features/tenants/action-failure.ts";
import { createDefaults, createTenantForm, reopenTenant } from "#lib/features/tenants/schema.ts";
import { createTenant, reopenTenant as reopen } from "#lib/features/tenants/tenants.server.ts";
import { requireOperation } from "#lib/server/permission.ts";
import { failForm, type FormMessage } from "#lib/server/form.ts";
import type { Actions, PageServerLoad } from "./$types";

type Create = z.infer<typeof createTenantForm>;

const KEY_REUSED =
  "Isian berubah sejak dikirim. Periksa daftar Lembaga Anda, lalu buka formulir lagi.";

export const load: PageServerLoad = async () => ({
  createForm: await superValidate<Create, FormMessage>(createDefaults, zod4(createTenantForm), {
    id: "create",
    errors: false,
  }),
});

export const actions = {
  create: async (event) => {
    await requireOperation(event, "POST /portal/tenants");
    const form = await superValidate<Create, FormMessage>(event, zod4(createTenantForm), {
      id: "create",
    });
    if (!form.valid) return fail(422, { form });
    try {
      await createTenant(event, form.data);
    } catch (cause) {
      return failForm(form, cause, event.locals.requestId, {
        text: { idempotency_key_reused: KEY_REUSED },
      });
    }
    return message(form, { type: "success", text: `Lembaga “${form.data.name}” dibuat.` });
  },

  reopen: async (event) => {
    await requireOperation(event, "POST /portal/me/tenants/{id}/reopen");
    const body = reopenTenant.safeParse(Object.fromEntries(await event.request.formData()));
    if (!body.success) return fail(400, {});
    try {
      await reopen(event, body.data.id);
    } catch (cause) {
      return actionFailure(event, cause, {
        invalid_state: "Lembaga ini tidak bisa dibuka kembali.",
      });
    }
    return { reopened: true };
  },
} satisfies Actions;
