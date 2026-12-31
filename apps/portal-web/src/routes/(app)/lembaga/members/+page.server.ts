import { fail, type RequestEvent } from "@sveltejs/kit";
import { message, superValidate } from "sveltekit-superforms";
import { zod4 } from "sveltekit-superforms/adapters";
import type { z } from "zod";
import { actionFailure } from "#lib/features/tenants/action-failure.ts";
import {
  changeRoles,
  inviteMember,
  removeMember,
  resendInvitation,
  withdrawInvitation,
} from "#lib/features/tenants/members.server.ts";
import { TENANT_NAMES } from "#lib/features/tenants/queries.ts";
import {
  changeRolesForm,
  inviteMemberForm,
  removeMemberForm,
} from "#lib/features/tenants/schema.ts";
import { requireActor } from "#lib/server/actor.ts";
import { failForm, type FormMessage } from "#lib/server/form.ts";
import { requireOperation, requireTenant, requireTenantCall } from "#lib/server/permission.ts";
import type { Actions, PageServerLoad } from "./$types";

type Invite = z.infer<typeof inviteMemberForm>;
type Roles = z.infer<typeof changeRolesForm>;
type Remove = z.infer<typeof removeMemberForm>;

const STALE = "Data ini sudah berubah. Muat ulang untuk mengambil yang terbaru.";

export const load: PageServerLoad = async (event) => {
  const active = await requireTenant(event);
  await requireOperation(event, "GET /portal/tenant/members"); // the 403 page without it
  event.depends(TENANT_NAMES); // the own roles can change on this page
  return {
    tenantId: active.id,
    // Only a Pemilik reaches a Pemilik or an Admin Lembaga (BR5). No operation names that key, so the role does.
    high: active.roles.includes("owner"),
    inviteForm: await superValidate<Invite, FormMessage>(zod4(inviteMemberForm), { errors: false }),
    rolesForm: await superValidate<Roles, FormMessage>(zod4(changeRolesForm), { errors: false }),
    removeForm: await superValidate<Remove, FormMessage>(zod4(removeMemberForm), { errors: false }),
  };
};

/** A button action of an invitation row: the fields of a plain form. */
async function rowAction<Done extends string>(
  event: RequestEvent,
  done: Done,
  run: (fields: Record<string, unknown>) => Promise<void>,
) {
  await requireActor(event);
  const fields = Object.fromEntries(await event.request.formData());
  try {
    await run(fields);
  } catch (cause) {
    return actionFailure(event, cause);
  }
  return { [done]: true } as Record<Done, boolean>; // reason: the one key is `done`
}

// Each form action: the session and the key come before the 422 of the form (FS01).
export const actions = {
  invite: async (event) => {
    await requireActor(event);
    const form = await superValidate<Invite, FormMessage>(event, zod4(inviteMemberForm));
    try {
      await requireTenantCall(event, "POST /portal/tenant/invitations", form.data.tenant_id);
      if (!form.valid) return fail(422, { form });
      await inviteMember(event, form.data);
    } catch (cause) {
      return failForm(form, cause, event.locals.requestId, {
        field: { already_member: "email", already_invited: "email", forbidden: "roles" },
      });
    }
    return message(form, { type: "success", text: "Undangan dikirim." });
  },

  roles: async (event) => {
    await requireActor(event);
    const form = await superValidate<Roles, FormMessage>(event, zod4(changeRolesForm));
    try {
      await requireTenantCall(event, "PUT /portal/tenant/members/{id}/roles", form.data.tenant_id);
      if (!form.valid) return fail(422, { form });
      await changeRoles(event, form.data);
    } catch (cause) {
      return failForm(form, cause, event.locals.requestId, {
        text: { stale_version: STALE },
        field: { forbidden: "roles" }, // the API decides who reaches a high role (BR5)
      });
    }
    return message(form, { type: "success", text: "Peran disimpan." });
  },

  remove: async (event) => {
    await requireActor(event);
    const form = await superValidate<Remove, FormMessage>(event, zod4(removeMemberForm));
    try {
      await requireTenantCall(
        event,
        "POST /portal/tenant/members/{id}/remove",
        form.data.tenant_id,
      );
      if (!form.valid) return fail(422, { form });
      await removeMember(event, form.data);
    } catch (cause) {
      return failForm(form, cause, event.locals.requestId, {
        text: { own_membership: "Anda tidak bisa menghapus keanggotaan sendiri." },
      });
    }
    return message(form, { type: "success", text: "Anggota dihapus." });
  },

  resend: (event) =>
    rowAction(event, "resent", ({ tenant_id, id, key }) =>
      resendInvitation(event, { tenant_id, id, key }),
    ),

  withdraw: (event) =>
    rowAction(event, "withdrawn", ({ tenant_id, id }) =>
      withdrawInvitation(event, { tenant_id, id }),
    ),
} satisfies Actions;
