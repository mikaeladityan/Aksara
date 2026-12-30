import type { Cookies } from "@sveltejs/kit";
import type { Preferences } from "#lib/components/shell/preferences.ts";

// The only file that names a cookie (FS02).
const SESSION = "__Host-admin-session";
const CHALLENGE = "__Host-admin-mfa";

/** `__Host-` needs secure, path "/", and no domain. Browsers accept it on http://localhost too. */
function write(cookies: Cookies, name: string, value: string, expiresAt: Date) {
  cookies.set(name, value, {
    path: "/",
    httpOnly: true,
    secure: true,
    sameSite: "lax",
    expires: expiresAt,
  });
}
const clear = (cookies: Cookies, name: string) => cookies.delete(name, { path: "/", secure: true });

export const readSession = (cookies: Cookies) => cookies.get(SESSION);
export const writeSession = (cookies: Cookies, token: string, expiresAt: Date) =>
  write(cookies, SESSION, token, expiresAt);
export const clearSession = (cookies: Cookies) => clear(cookies, SESSION);

export const readChallenge = (cookies: Cookies) => cookies.get(CHALLENGE);
export const writeChallenge = (cookies: Cookies, token: string, expiresAt: Date) =>
  write(cookies, CHALLENGE, token, expiresAt);
export const clearChallenge = (cookies: Cookies) => clear(cookies, CHALLENGE);

/** The cookie may be gone from `cookies` already: a 401 of the API clears it in the same request (BR24). */
export const broughtSession = (request: Request) =>
  (request.headers.get("cookie") ?? "")
    .split(";")
    .some((part) => part.trim().startsWith(`${SESSION}=`));

const YEAR_SECONDS = 365 * 24 * 60 * 60;

/** The chosen theme. Only a known word goes into the page. */
export function readTheme(cookies: Cookies): "light" | "dark" | "" {
  const theme = cookies.get("theme");
  return theme === "light" || theme === "dark" ? theme : "";
}

export const readSidebar = (cookies: Cookies): "open" | "collapsed" =>
  cookies.get("sidebar") === "collapsed" ? "collapsed" : "open";

export function writePreferences(cookies: Cookies, { theme, sidebar }: Preferences) {
  const save = (name: string, value: string) =>
    cookies.set(name, value, {
      path: "/",
      httpOnly: true,
      secure: true,
      sameSite: "lax",
      maxAge: YEAR_SECONDS,
    });
  // "system" is the absence of a choice: the page then has no class (DESIGN.md → Themes).
  if (theme === "system") cookies.delete("theme", { path: "/", secure: true });
  else if (theme) save("theme", theme);
  if (sidebar) save("sidebar", sidebar);
}
