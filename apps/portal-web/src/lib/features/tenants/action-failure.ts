import { ApiError, GENERIC } from "@aksara/web-core/api-error";
import { log } from "@aksara/web-core/log";
import { fail, type RequestEvent } from "@sveltejs/kit";
import { tenantTexts } from "./messages.ts";

/** The result of a button action without a form: the text for its dialog, and the code for the page (FF06). */
export function actionFailure(
  event: RequestEvent,
  cause: unknown,
  extra: Record<string, string> = {},
) {
  if (!(cause instanceof ApiError)) {
    log("error", "unexpected error in an action", {
      requestId: event.locals.requestId,
      stack: cause instanceof Error ? cause.stack : "not an Error",
    });
    return fail(500, { error: GENERIC, code: "internal" });
  }
  // A dead session ends the page, not the dialog.
  if (cause.status === 401) throw cause;
  const texts = { ...tenantTexts(cause), ...extra };
  const error = Object.hasOwn(texts, cause.code) ? texts[cause.code] : cause.message;
  return fail(cause.status, { error: error ?? cause.message, code: cause.code });
}
