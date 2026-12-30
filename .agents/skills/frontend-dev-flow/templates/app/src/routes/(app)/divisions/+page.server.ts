import { fail } from "@sveltejs/kit";
import { message, superValidate } from "sveltekit-superforms";
import { zod4 } from "sveltekit-superforms/adapters";
import type { z } from "zod";
import { createDivision, editDivision } from "#lib/features/divisions/divisions.server.ts";
import { createDivisionForm, editDivisionForm } from "#lib/features/divisions/schema.ts";
import { failForm, type FormMessage } from "#lib/server/form.ts";
import { requireOperation } from "#lib/server/permission.ts";
import type { Actions, PageServerLoad } from "./$types";

type Create = z.infer<typeof createDivisionForm>;
type Edit = z.infer<typeof editDivisionForm>;

export const load: PageServerLoad = async () => ({
  createForm: await superValidate<Create, FormMessage>(zod4(createDivisionForm)),
  editForm: await superValidate<Edit, FormMessage>(zod4(editDivisionForm), { errors: false }),
});

export const actions = {
  create: async (event) => {
    await requireOperation(event, "POST /admin/divisions"); // before the body is read (FS01)
    const form = await superValidate<Create, FormMessage>(event, zod4(createDivisionForm));
    if (!form.valid) return fail(422, { form });
    try {
      await createDivision(event, form.data);
    } catch (cause) {
      return failForm(form, cause, event.locals.requestId);
    }
    return message(form, { type: "success", text: "Divisi ditambahkan." });
  },
  edit: async (event) => {
    await requireOperation(event, "PATCH /admin/divisions/{id}");
    const form = await superValidate<Edit, FormMessage>(event, zod4(editDivisionForm));
    if (!form.valid) return fail(422, { form });
    try {
      await editDivision(event, form.data);
    } catch (cause) {
      return failForm(form, cause, event.locals.requestId);
    }
    return message(form, { type: "success", text: "Divisi disimpan." });
  },
} satisfies Actions;
