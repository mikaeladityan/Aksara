import { GENERIC } from "@aksara/web-core/api-error";
import type { SubmitFunction } from "$app/forms";

export type ActionFailure = { error?: string; code?: string };

type Options<Success> = {
  /** False while a first answer is on its way: a disabled button alone is not a guard. */
  start: () => boolean;
  onDone: (data: Success) => void;
  onFailed: (text: string, code?: string, status?: number) => void;
};

/** True when the API answered with a definite no. Else the answer is lost and the effect can exist (DS-M07). */
export const isRefusal = (status?: number, code?: string) =>
  status !== undefined && status < 500 && code !== "idempotency_in_progress";

/** The `enhance` handler of a button action without a form (action-failure.ts holds the server side). */
export function actionSubmit<Success extends Record<string, unknown>>({
  start,
  onDone,
  onFailed,
}: Options<Success>): SubmitFunction<Success, ActionFailure> {
  return ({ cancel }) => {
    if (!start()) return cancel();
    return async ({ result, update }) => {
      if (result.type === "success" && result.data) onDone(result.data);
      else if (result.type === "failure") {
        onFailed(result.data?.error ?? GENERIC, result.data?.code, result.status);
      } else if (result.type === "error") onFailed(result.error.message);
      else await update();
    };
  };
}
