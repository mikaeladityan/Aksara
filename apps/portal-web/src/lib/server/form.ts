import { ApiError, GENERIC } from "@aksara/web-core/api-error";
import { log } from "@aksara/web-core/log";
import { fail, isHttpError, isRedirect } from "@sveltejs/kit";
import { message, setError, type SuperValidated } from "sveltekit-superforms";
import { tenantTexts } from "#lib/features/tenants/messages.ts";

export type FormMessage = { type: "success" | "error"; text: string; code?: string };

const UNKNOWN_FIELD = "Isian ini belum benar.";

type Options = {
  /** API code to Indonesian text: a detail code goes to its field, the body code to the form. */
  text?: Record<string, string>;
  /** API body code to the field that shows its text, for a refusal of one field. */
  field?: Record<string, string>;
  /** A 401 is a form message, not a session end: the sign-in and the code step. */
  keep401?: boolean;
};

const lookup = (text: Record<string, string>, code: string) =>
  Object.hasOwn(text, code) ? text[code] : undefined;

/** Turns a failed API call into field errors or one form message (FF06). */
export function failForm<T extends Record<string, unknown>>(
  form: SuperValidated<T, FormMessage>,
  cause: unknown,
  requestId: string,
  { text = {}, field = {}, keep401 = false }: Options = {},
) {
  // `redirect()` and `error()` throw: they are not failures of the form.
  if (isRedirect(cause) || isHttpError(cause)) throw cause;
  if (!(cause instanceof ApiError)) {
    log("error", "unexpected error in an action", {
      requestId,
      stack: cause instanceof Error ? cause.stack : "not an Error",
    });
    return message(form, { type: "error", text: GENERIC }, { status: 500 });
  }
  // A dead session ends the page, not the form: handleError and the layout take over.
  if (cause.status === 401 && !keep401) throw cause;
  const fields = cause.details.filter(({ path }) => Object.hasOwn(form.data, path));
  for (const { path, code } of fields) {
    setError(form, path as never, lookup(text, code) ?? UNKNOWN_FIELD); // reason: the filter checked the path
  }
  if (fields.length > 0) return fail(422, { form });
  // The Lembaga codes have one text in every form (ui.md → Messages).
  const bodyText =
    lookup(text, cause.code) ?? lookup(tenantTexts(cause), cause.code) ?? cause.message;
  const path = lookup(field, cause.code);
  if (path !== undefined && Object.hasOwn(form.data, path)) {
    setError(form, path as never, bodyText); // reason: checked by the line above
    return fail(cause.status, { form });
  }
  return message(
    form,
    { type: "error", text: bodyText, code: cause.code },
    { status: cause.status as 400 }, // reason: any 4xx or 5xx
  );
}
