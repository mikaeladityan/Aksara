import { fail } from "@sveltejs/kit";
import { message, superValidate } from "sveltekit-superforms";
import { zod4 } from "sveltekit-superforms/adapters";
import type { z } from "zod";
import { moveAccount } from "#lib/features/accounts/accounts.server.ts";
import { accountCreateTexts, accountTexts } from "#lib/features/accounts/messages.ts";
import { moveIntoForm } from "#lib/features/accounts/schema.ts";
import { chartActions } from "#lib/features/organization/chart-actions.server.ts";
import { permissionActions } from "#lib/features/organization/permission-actions.server.ts";
import { positionActions } from "#lib/features/organization/position-actions.server.ts";
import {
  confirmForm,
  createDivisionForm,
  newPositionRoleForm,
  reasonForm,
  roleForm,
  updateDivisionForm,
} from "#lib/features/organization/schema.ts";
import { failForm, type FormMessage } from "#lib/server/form.ts";
import { requireOperation } from "#lib/server/permission.ts";
import type { Actions, PageServerLoad } from "./$types";

type Move = z.infer<typeof moveIntoForm>;

// Without the key the person gets the 403 page. The forms are blank: each form on the screen sets
// its own id and its own values.
export const load: PageServerLoad = async (event) => {
  const actor = await requireOperation(event, "GET /admin/organization");
  return {
    // UX only: it says which system moves and deletes to offer.
    superAdmin: actor.all_permissions,
    createForm: await superValidate(zod4(createDivisionForm)),
    renameForm: await superValidate(zod4(updateDivisionForm)),
    reasonForm: await superValidate(zod4(reasonForm)),
    confirmForm: await superValidate(zod4(confirmForm)),
    roleForm: await superValidate(zod4(roleForm)),
    positionRoleForm: await superValidate(zod4(newPositionRoleForm)),
    moveForm: await superValidate<Move, FormMessage>(zod4(moveIntoForm)),
  };
};

export const actions = {
  ...chartActions,
  ...positionActions,
  ...permissionActions,
  // Here: it belongs to the Accounts, and the organization does not import them (FA03).
  moveHere: async (event) => {
    await requireOperation(event, "POST /admin/accounts/{id}/role");
    const form = await superValidate<Move, FormMessage>(event, zod4(moveIntoForm));
    if (!form.valid) return fail(400, { form });
    const { account_id, ...move } = form.data;
    try {
      await moveAccount(event, account_id, move);
    } catch (cause) {
      return failForm(form, cause, event.locals.requestId, {
        text: { ...accountTexts, inactive: accountCreateTexts.inactive ?? "" },
      });
    }
    return message(form, { type: "success", text: "Jabatan dipindah." });
  },
} satisfies Actions;
