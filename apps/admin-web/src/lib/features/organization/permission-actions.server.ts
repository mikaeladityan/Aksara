// The form action of the dialog "Hak akses". The route of /organization spreads it into its `actions`.
import { ApiError } from "@aksara/web-core/api-error";
import { fail, type RequestEvent } from "@sveltejs/kit";
import { message, superValidate } from "sveltekit-superforms";
import { zod4 } from "sveltekit-superforms/adapters";
import type { z } from "zod";
import { organizationTexts, organizationToasts } from "#lib/features/organization/messages.ts";
import { setRolePermissions } from "#lib/features/organization/organization.server.ts";
import { setPermissionsForm } from "#lib/features/organization/schema.ts";
import { failForm, type FormMessage } from "#lib/server/form.ts";
import { requireOperation } from "#lib/server/permission.ts";

/** A refusal about keys names each one, so the dialog marks its card. */
export type PermissionMessage = FormMessage & { keys?: string[] };

export const permissionActions = {
  setPermissions: async (event: RequestEvent) => {
    await requireOperation(event, "PUT /admin/roles/{id}/permissions"); // before the body (FS01)
    const form = await superValidate<z.infer<typeof setPermissionsForm>, PermissionMessage>(
      event,
      zod4(setPermissionsForm),
    );
    if (!form.valid) return fail(400, { form });
    try {
      await setRolePermissions(event, form.data.id, form.data);
    } catch (cause) {
      const rows = cause instanceof ApiError ? cause.details : [];
      const keys = rows.filter(({ path }) => path === "permissions").map((row) => row.message);
      if (cause instanceof ApiError && keys.length > 0) {
        const text = organizationTexts[cause.code] ?? cause.message;
        return message(
          form,
          { type: "error", text, code: cause.code, keys },
          { status: cause.status as 400 }, // reason: any 4xx
        );
      }
      return failForm(form, cause, event.locals.requestId, { text: organizationTexts });
    }
    return message(form, { type: "success", text: organizationToasts.permissionsSaved });
  },
} satisfies Record<string, (event: RequestEvent) => Promise<unknown>>;
