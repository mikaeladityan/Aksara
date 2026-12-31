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
  // A session that ended goes to the sign-in: the draft cannot be saved any more. Every other way there asks,
  // for example Back after a sign-in that opened this page directly.
  const ended = to?.url.pathname === "/login" && to.url.searchParams.get("reason") === "ended";
  if (!dirty || ended) return "pass";
  // The tab closes: only the browser can ask.
  return willUnload || !to ? "browser" : "ask";
}
