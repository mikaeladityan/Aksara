/** What a navigation does to a page with a draft (DS-O05). */
export function leaveStep({
  dirty,
  to,
  willUnload,
}: {
  dirty: boolean;
  to: { url: URL } | null;
  willUnload: boolean;
}) {
  // A session that ended goes to the sign-in: the draft cannot be saved any more.
  if (!dirty || to?.url.pathname === "/login") return "pass";
  // The tab closes: only the browser can ask.
  return willUnload || !to ? "browser" : "ask";
}
