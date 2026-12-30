import type { Operation } from "@aksara/api-client";
import { ApiError } from "@aksara/web-core/api-error";
import { fail, type RequestEvent } from "@sveltejs/kit";
import { message, superValidate } from "sveltekit-superforms";
import { zod4 } from "sveltekit-superforms/adapters";
import type { z } from "zod";
import {
  moveAccount,
  reactivateAccount,
  resetAccountMfa,
  resetAccountPassword,
  revokeAccountSessions,
  suspendAccount,
  unlockAccount,
  updateAccount,
} from "#lib/features/accounts/accounts.server.ts";
import type { ActionName } from "#lib/features/accounts/actions.ts";
import { accountCreateTexts, accountTexts } from "#lib/features/accounts/messages.ts";
import {
  editAccountForm,
  moveAccountForm,
  reasonForm,
  resetPasswordForm,
} from "#lib/features/accounts/schema.ts";
import { failForm, type FormMessage } from "#lib/server/form.ts";
import { requireOperation } from "#lib/server/permission.ts";
import type { Actions, PageServerLoad } from "./$types";

type Edit = z.infer<typeof editAccountForm>;
type Move = z.infer<typeof moveAccountForm>;
type Reason = z.infer<typeof reasonForm>;
type Reset = z.infer<typeof resetPasswordForm>;

export const load: PageServerLoad = async ({ locals }) => ({
  // UX only: it hides the actions on a Super Admin from a person without the flag.
  superAdmin: (await locals.actor())?.all_permissions === true,
  // No id here: see the load test. Each form on the page sets the id of its action.
  editForm: await superValidate<Edit, FormMessage>(zod4(editAccountForm)),
  moveForm: await superValidate<Move, FormMessage>(zod4(moveAccountForm)),
  reasonForm: await superValidate<Reason, FormMessage>(zod4(reasonForm)),
  resetForm: await superValidate<Reset, FormMessage>(zod4(resetPasswordForm)),
});

/** An action that takes a reason only. Its form has the name of the action. */
function reasonAction(
  name: ActionName,
  operation: Operation,
  run: (event: RequestEvent, id: string, input: Reason) => Promise<unknown>,
  done: string,
) {
  return async (event: RequestEvent) => {
    await requireOperation(event, operation); // before the body is read (FS01)
    const form = await superValidate<Reason, FormMessage>(event, zod4(reasonForm), { id: name });
    if (!form.valid) return fail(400, { form });
    try {
      await run(event, event.params.id ?? "", form.data);
    } catch (cause) {
      return failForm(form, cause, event.locals.requestId, { text: accountTexts });
    }
    return message(form, { type: "success", text: done });
  };
}

export const actions = {
  edit: async (event) => {
    await requireOperation(event, "PATCH /admin/accounts/{id}");
    const form = await superValidate<Edit, FormMessage>(event, zod4(editAccountForm), {
      id: "edit",
    });
    if (!form.valid) return fail(400, { form });
    try {
      const { version } = await updateAccount(event, event.params.id, form.data);
      // BR19: an edit that changes nothing keeps the version.
      return version === form.data.version
        ? message(form, { type: "success", code: "unchanged", text: "Tidak ada perubahan." })
        : message(form, { type: "success", text: "Akun disimpan." });
    } catch (cause) {
      return failForm(form, cause, event.locals.requestId, {
        text: accountTexts,
        field: { email_taken: "email" },
      });
    }
  },

  move: async (event) => {
    await requireOperation(event, "POST /admin/accounts/{id}/role");
    const form = await superValidate<Move, FormMessage>(event, zod4(moveAccountForm), {
      id: "move",
    });
    if (!form.valid) return fail(400, { form });
    try {
      await moveAccount(event, event.params.id, form.data);
    } catch (cause) {
      // The API names the path of a refusal: the new Jabatan, or the account itself.
      const jabatan =
        cause instanceof ApiError && cause.details.some(({ path }) => path === "role_id");
      return failForm(form, cause, event.locals.requestId, {
        text: jabatan ? accountCreateTexts : accountTexts,
        field: { inactive: "role_id" },
      });
    }
    return message(form, { type: "success", text: "Jabatan dipindah." });
  },

  suspend: reasonAction(
    "suspend",
    "POST /admin/accounts/{id}/suspend",
    suspendAccount,
    "Akun ditangguhkan.",
  ),
  reactivate: reasonAction(
    "reactivate",
    "POST /admin/accounts/{id}/reactivate",
    reactivateAccount,
    "Akun diaktifkan.",
  ),
  unlock: reasonAction(
    "unlock",
    "POST /admin/accounts/{id}/unlock",
    unlockAccount,
    "Kunci dibuka.",
  ),
  resetMfa: reasonAction(
    "resetMfa",
    "POST /admin/accounts/{id}/mfa-reset",
    resetAccountMfa,
    "MFA direset.",
  ),
  endSessions: reasonAction(
    "endSessions",
    "POST /admin/accounts/{id}/sessions/revoke",
    revokeAccountSessions,
    "Semua sesi diakhiri.",
  ),

  resetPassword: async (event) => {
    await requireOperation(event, "POST /admin/accounts/{id}/password-reset");
    const form = await superValidate<Reset, FormMessage>(event, zod4(resetPasswordForm), {
      id: "resetPassword",
    });
    const input = { ...form.data };
    // No password goes back to the browser.
    form.data.password = "";
    if (!form.valid) return fail(400, { form });
    try {
      await resetAccountPassword(event, event.params.id, input);
    } catch (cause) {
      return failForm(form, cause, event.locals.requestId, { text: accountTexts });
    }
    return message(form, { type: "success", text: "Password direset." });
  },
} satisfies Actions;
