import { fail } from "@sveltejs/kit";
import { message, superValidate } from "sveltekit-superforms";
import { zod4 } from "sveltekit-superforms/adapters";
import type { z } from "zod";
import { actionFailure } from "#lib/features/tenants/action-failure.ts";
import { closeTenantForm, editDefaults, editTenantForm } from "#lib/features/tenants/schema.ts";
import { closeTenant, leaveTenant, updateTenant } from "#lib/features/tenants/tenants.server.ts";
import { requireActor } from "#lib/server/actor.ts";
import { failForm, type FormMessage } from "#lib/server/form.ts";
import { requireTenant, requireTenantCall } from "#lib/server/permission.ts";
import type { Actions, PageServerLoad } from "./$types";

type Edit = z.infer<typeof editTenantForm>;
type Close = z.infer<typeof closeTenantForm>;

const STALE = "Data ini sudah berubah. Muat ulang untuk mengambil yang terbaru.";
const NAME_MISMATCH = "Nama yang diketik tidak sama dengan nama Lembaga.";

export const load: PageServerLoad = async (event) => {
  const active = await requireTenant(event);
  return {
    tenantId: active.id,
    editForm: await superValidate<Edit, FormMessage>(editDefaults, zod4(editTenantForm), {
      errors: false,
    }),
    closeForm: await superValidate<Close, FormMessage>(zod4(closeTenantForm)),
  };
};

// Each form action: the session and the key come before the 422 of the form (FS01).
export const actions = {
  edit: async (event) => {
    await requireActor(event);
    const form = await superValidate<Edit, FormMessage>(event, zod4(editTenantForm));
    try {
      await requireTenantCall(event, "PATCH /portal/tenant", form.data.tenant_id);
      if (!form.valid) return fail(422, { form });
      await updateTenant(event, form.data);
    } catch (cause) {
      return failForm(form, cause, event.locals.requestId, { text: { stale_version: STALE } });
    }
    return message(form, { type: "success", text: "Profil Lembaga disimpan." });
  },

  close: async (event) => {
    await requireActor(event);
    const form = await superValidate<Close, FormMessage>(event, zod4(closeTenantForm));
    try {
      await requireTenantCall(event, "POST /portal/tenant/close", form.data.tenant_id);
      if (!form.valid) return fail(422, { form });
      await closeTenant(event, form.data);
    } catch (cause) {
      return failForm(form, cause, event.locals.requestId, {
        text: { name_mismatch: NAME_MISMATCH },
        field: { name_mismatch: "name" },
      });
    }
    return message(form, { type: "success", text: `Lembaga “${form.data.name}” ditutup.` });
  },

  leave: async (event) => {
    await requireActor(event);
    const sent = (await event.request.formData()).get("tenant_id");
    try {
      await leaveTenant(event, sent);
    } catch (cause) {
      return actionFailure(event, cause);
    }
    return { left: true };
  },
} satisfies Actions;
