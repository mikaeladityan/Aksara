import { GENERIC } from "@aksara/web-core/api-error";
import type { SubmitFunction } from "$app/forms";

type Success = { ended: boolean };
type Failure = { endError?: string };

type Options = {
  /** The session that the question is about; nothing when no question is open. */
  target: () => string | undefined;
  /** False while a first answer is on its way. */
  start: () => boolean;
  onEnded: () => void;
  onFailed: (text: string) => void;
  /** The list may be old, or the own session dead: read it again. */
  onChanged: () => void;
};

export function endSessionSubmit(options: Options): SubmitFunction<Success, Failure> {
  return ({ formData, cancel }) => {
    const id = options.target();
    if (!id || !options.start()) return cancel();
    formData.set("id", id);
    return async ({ result, update }) => {
      if (result.type === "success") options.onEnded();
      else if (result.type === "failure") options.onFailed(result.data?.endError ?? GENERIC);
      else if (result.type === "error") {
        options.onFailed(result.error.message);
        // A dead session: the read of the list then goes to the sign-in.
        options.onChanged();
      } else await update();
    };
  };
}
