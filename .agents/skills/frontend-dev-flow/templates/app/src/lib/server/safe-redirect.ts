const HERE = "http://here.invalid";

/** Where the browser goes with this path, or null when it leaves the site. */
function localPath(target: string): string | null {
  const url = URL.parse(target, HERE); // null for `//[`, where `new URL` throws
  return url?.origin === HERE ? url.pathname + url.search : null;
}

/**
 * Only a path of this site (FS04). The result is checked again: the parser turns `/.//evil.test` into `//evil.test`,
 * which is another site.
 */
export function safeRedirect(target: string | null, fallback = "/divisions"): string {
  const path = target?.startsWith("/") ? localPath(target) : null;
  return path !== null && localPath(path) === path ? path : fallback;
}
