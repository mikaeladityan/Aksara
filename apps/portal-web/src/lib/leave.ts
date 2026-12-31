/** What a navigation does to a page with a draft (DS-O05). */
export function leaveStep({
  dirty,
  to,
  back,
  willUnload,
}: {
  dirty: boolean;
  to: { url: URL } | null;
  /** Back or Forward of the browser. */
  back: boolean;
  willUnload: boolean;
}) {
  // The app itself opens the sign-in only after the session is over: the draft cannot be saved any more.
  if (!dirty || (to?.url.pathname === "/login" && !back)) return "pass";
  // The tab closes: only the browser can ask.
  return willUnload || !to ? "browser" : "ask";
}
