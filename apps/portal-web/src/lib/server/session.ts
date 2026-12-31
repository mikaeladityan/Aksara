import type { Cookies } from "@sveltejs/kit";

// The only file that names a cookie (FS02).
const SESSION = "__Host-portal-session";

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

/** The cookie may be gone from `cookies` already: a 401 of the API clears it in the same request (BR9). */
export const broughtSession = (request: Request) =>
  (request.headers.get("cookie") ?? "")
    .split(";")
    .some((part) => part.trim().startsWith(`${SESSION}=`));

/** The chosen theme. Only a known word goes into the page. */
export function readTheme(cookies: Cookies): "light" | "dark" | "" {
  const theme = cookies.get("theme");
  return theme === "light" || theme === "dark" ? theme : "";
}
