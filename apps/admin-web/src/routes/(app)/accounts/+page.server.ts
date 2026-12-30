import { fail } from "@sveltejs/kit";
import { message, superValidate } from "sveltekit-superforms";
import { zod4 } from "sveltekit-superforms/adapters";
import type { z } from "zod";
import { createAccount } from "#lib/features/accounts/accounts.server.ts";
import { accountCreateTexts } from "#lib/features/accounts/messages.ts";
import { createAccountForm } from "#lib/features/accounts/schema.ts";
import { failForm, type FormMessage } from "#lib/server/form.ts";
import { requireOperation } from "#lib/server/permission.ts";
import type { Actions, PageServerLoad } from "./$types";

type Create = z.infer<typeof createAccountForm>;

export const load: PageServerLoad = async () => ({
  createForm: await superValidate<Create, FormMessage>(zod4(createAccountForm), { id: "create" }),
});

export const actions = {
  create: async (event) => {
    await requireOperation(event, "POST /admin/accounts"); // before the body is read (FS01)
    const form = await superValidate<Create, FormMessage>(event, zod4(createAccountForm), {
      id: "create",
    });
    const input = { ...form.data };
    // No password goes back to the browser.
    form.data.password = "";
    if (!form.valid) return fail(400, { form });

    try {
      const { id } = await createAccount(event, input);
      return { ...message(form, { type: "success", text: "Akun dibuat." }), id };
    } catch (cause) {
      return failForm(form, cause, event.locals.requestId, {
        text: accountCreateTexts,
        field: {
          email_taken: "email",
          inactive: "role_id",
          permission_not_held: "role_id",
        },
      });
    }
  },
} satisfies Actions;
