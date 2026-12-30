// The form actions of the tab "Posisi". The route of /organization spreads them into its `actions`.
import type { RequestEvent } from "@sveltejs/kit";
import { fail } from "@sveltejs/kit";
import { message, superValidate } from "sveltekit-superforms";
import { zod4 } from "sveltekit-superforms/adapters";
import type { z } from "zod";
import {
  organizationFields,
  organizationTexts,
  organizationToasts,
} from "#lib/features/organization/messages.ts";
import {
  createPosition,
  deletePosition,
  orderPositions,
  updatePosition,
} from "#lib/features/organization/organization.server.ts";
import {
  deletePositionForm,
  editPositionForm,
  positionForm,
  positionOrderForm,
} from "#lib/features/organization/schema.ts";
import { failForm, type FormMessage } from "#lib/server/form.ts";
import { requireOperation } from "#lib/server/permission.ts";

const refusal = { text: organizationTexts, field: organizationFields };

export const positionActions = {
  createPosition: async (event: RequestEvent) => {
    await requireOperation(event, "POST /admin/positions"); // before the body is read (FS01)
    const form = await superValidate<z.infer<typeof positionForm>, FormMessage>(
      event,
      zod4(positionForm),
    );
    if (!form.valid) return fail(400, { form });
    try {
      await createPosition(event, form.data);
    } catch (cause) {
      return failForm(form, cause, event.locals.requestId, refusal);
    }
    return message(form, { type: "success", text: organizationToasts.positionCreated });
  },

  updatePosition: async (event: RequestEvent) => {
    await requireOperation(event, "PATCH /admin/positions/{id}");
    const form = await superValidate<z.infer<typeof editPositionForm>, FormMessage>(
      event,
      zod4(editPositionForm),
    );
    if (!form.valid) return fail(400, { form });
    try {
      await updatePosition(event, form.data.id, form.data);
    } catch (cause) {
      return failForm(form, cause, event.locals.requestId, refusal);
    }
    return message(form, { type: "success", text: organizationToasts.positionSaved });
  },

  orderPositions: async (event: RequestEvent) => {
    await requireOperation(event, "PUT /admin/positions/order");
    const form = await superValidate<z.infer<typeof positionOrderForm>, FormMessage>(
      event,
      zod4(positionOrderForm),
    );
    if (!form.valid) return fail(400, { form });
    try {
      await orderPositions(event, form.data);
    } catch (cause) {
      return failForm(form, cause, event.locals.requestId, refusal);
    }
    return message(form, { type: "success", text: organizationToasts.orderSaved });
  },

  deletePosition: async (event: RequestEvent) => {
    await requireOperation(event, "DELETE /admin/positions/{id}");
    const form = await superValidate<z.infer<typeof deletePositionForm>, FormMessage>(
      event,
      zod4(deletePositionForm),
    );
    if (!form.valid) return fail(400, { form });
    try {
      await deletePosition(event, form.data.id);
    } catch (cause) {
      return failForm(form, cause, event.locals.requestId, refusal);
    }
    return message(form, { type: "success", text: organizationToasts.positionDeleted });
  },
} satisfies Record<string, (event: RequestEvent) => Promise<unknown>>;
