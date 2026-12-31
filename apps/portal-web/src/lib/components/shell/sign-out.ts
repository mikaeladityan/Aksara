import type { QueryClient } from "@tanstack/svelte-query";
import type { SubmitFunction } from "$app/forms";

/** The other tabs load again, and this tab keeps no data of the person who left (FD05). */
export function endSession(client: QueryClient, tabs: { signedOut: () => void } | undefined) {
  tabs?.signedOut();
  client.clear();
}

// Only after the answer: the cookie is gone then, so a tab that loads again sees the sign-in.
export function signOutSubmit(onSignedOut: () => void): SubmitFunction {
  return () =>
    async ({ result, update }) => {
      if (result.type === "redirect") onSignedOut();
      await update();
    };
}
