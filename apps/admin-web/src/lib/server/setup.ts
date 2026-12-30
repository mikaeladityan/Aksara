import type { Actor } from "./permission.ts";

/** The forced step that is due first, or null when the account is ready. */
export function dueStep(actor: Actor): "password" | "mfa" | null {
  if (actor.password_reset_required) return "password";
  return actor.mfa_enrolled ? null : "mfa";
}
