import { fail, isHttpError, isRedirect } from "@sveltejs/kit";
import { type SuperValidated, message, setError } from "sveltekit-superforms";
import { ApiError, GENERIC } from "./api-error.ts";
import { log } from "./log.ts";

export type FormMessage = { type: "success" | "error"; text: string; code?: string };

/** Turns a failed API call into field errors or one form message (FF06). */
export function failForm<T extends Record<string, unknown>>(
  form: SuperValidated<T, FormMessage>,
  cause: unknown,
  requestId: string,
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
  if (cause.status === 401) throw cause;
  const fields = cause.details.filter(({ path }) => path in form.data);
  for (const { path, message: text } of fields) setError(form, path as never, text); // reason: checked by the filter
  if (fields.length > 0) return fail(422, { form });
  return message(
    form,
    { type: "error", text: cause.message, code: cause.code },
    { status: cause.status as 400 },
  ); // reason: any 4xx or 5xx
}
