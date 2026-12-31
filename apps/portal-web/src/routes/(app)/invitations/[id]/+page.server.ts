import type { RequestEvent } from "@sveltejs/kit";
import { actionFailure } from "#lib/features/tenants/action-failure.ts";
import { answerInvitation } from "#lib/features/tenants/tenants.server.ts";
import type { Actions } from "./$types";

/** The invitation is the one of the address: no field of the form names it. */
async function answer(event: RequestEvent, done: "accept" | "decline") {
  try {
    await answerInvitation(event, event.params.id, done);
  } catch (cause) {
    return actionFailure(event, cause);
  }
  return { done };
}

export const actions = {
  accept: (event) => answer(event, "accept"),
  decline: (event) => answer(event, "decline"),
} satisfies Actions;
