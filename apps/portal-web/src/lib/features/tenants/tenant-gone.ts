// A page of the active Lembaga can lose it at any call: a removal, a leave in another tab, or a close.
// Then the home page opens with the text of the code (ui.md → Messages).

export const TENANT_GONE = "Lembaga ini sudah tidak bisa Anda buka.";

const CODES = new Set(["not_a_member", "no_active_tenant"]);

export const isTenantGone = (code: string | undefined) => code !== undefined && CODES.has(code);

/** `changeTenant` is the one of `useTenantChange`. True when the page is leaving. */
export function leaveIfGone(
  code: string | undefined,
  changeTenant: (path: "/", notice: string) => Promise<void>,
) {
  if (!isTenantGone(code)) return false;
  void changeTenant("/", TENANT_GONE);
  return true;
}
