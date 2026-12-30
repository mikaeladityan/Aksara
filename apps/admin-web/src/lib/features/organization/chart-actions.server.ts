// The form actions of the chart and its two sheets. The route spreads them into its `actions`.
import type { Operation } from "@aksara/api-client";
import { ApiError } from "@aksara/web-core/api-error";
import { fail, type RequestEvent } from "@sveltejs/kit";
import { message, superValidate, type SuperValidated } from "sveltekit-superforms";
import { zod4 } from "sveltekit-superforms/adapters";
import type { z } from "zod";
import { failForm, type FormMessage } from "#lib/server/form.ts";
import { requireOperation } from "#lib/server/permission.ts";
import { organizationFields, organizationTexts, organizationToasts } from "./messages.ts";
import {
  createDivision,
  createPosition,
  createRole,
  deleteDivision,
  deleteRole,
  hideDivision,
  showDivision,
  updateDivision,
} from "./organization.server.ts";
import {
  confirmForm,
  createDivisionForm,
  newPositionRoleForm,
  reasonForm,
  roleForm,
  updateDivisionForm,
} from "./schema.ts";

/**
 * Checks the key, validates the posted form, runs, and answers with a message. The form keeps the
 * posted id: each form of the screen has its own.
 */
function action<S extends z.ZodType<Record<string, unknown>, Record<string, unknown>>>(
  operations: readonly Operation[],
  schema: S,
  run: (event: RequestEvent, data: z.output<S>, id: string) => Promise<unknown>,
  done: string,
) {
  return async (event: RequestEvent) => {
    for (const operation of operations) await requireOperation(event, operation); // FS01
    const form = (await superValidate(event, zod4(schema))) as SuperValidated<
      z.output<S>,
      FormMessage
    >; // reason: `message` takes the shape of the schema
    if (!form.valid) return fail(400, { form });
    try {
      await run(event, form.data, event.url.searchParams.get("id") ?? "");
    } catch (cause) {
      return failForm(form, cause, event.locals.requestId, {
        text: organizationTexts,
        field: organizationFields,
      });
    }
    return message(form, { type: "success" as const, text: done });
  };
}

export const chartActions = {
  createDivision: action(
    ["POST /admin/divisions"],
    createDivisionForm,
    createDivision,
    organizationToasts.divisionCreated,
  ),
  saveDivision: action(
    ["PATCH /admin/divisions/{id}"],
    updateDivisionForm,
    (event, data, id) => updateDivision(event, id, data),
    organizationToasts.divisionSaved,
  ),
  hideDivision: action(
    ["POST /admin/divisions/{id}/hide"],
    reasonForm,
    (event, data, id) => hideDivision(event, id, data),
    organizationToasts.divisionHidden,
  ),
  showDivision: action(
    ["POST /admin/divisions/{id}/show"],
    reasonForm,
    (event, data, id) => showDivision(event, id, data),
    organizationToasts.divisionShown,
  ),
  deleteDivision: action(
    ["DELETE /admin/divisions/{id}"],
    confirmForm,
    (event, _, id) => deleteDivision(event, id),
    organizationToasts.divisionDeleted,
  ),
  createRole: action(["POST /admin/roles"], roleForm, createRole, organizationToasts.roleCreated),
  // Two calls: a failure of the second leaves an unused Posisi, which "Tambah jabatan" then offers.
  createPositionRole: action(
    ["POST /admin/positions", "POST /admin/roles"],
    newPositionRoleForm,
    async (event, { division_id, name }) => {
      const { id } = await createPosition(event, { name, is_cross_division: false });
      try {
        await createRole(event, { division_id, position_id: id });
      } catch (cause) {
        // A refusal of the Jabatan must not mark the name of the new Posisi.
        if (cause instanceof ApiError && cause.code === "name_taken") {
          throw new ApiError(cause.status, "role_exists");
        }
        throw cause;
      }
    },
    organizationToasts.roleCreated,
  ),
  deleteRole: action(
    ["DELETE /admin/roles/{id}"],
    confirmForm,
    (event, _, id) => deleteRole(event, id),
    organizationToasts.roleDeleted,
  ),
};
