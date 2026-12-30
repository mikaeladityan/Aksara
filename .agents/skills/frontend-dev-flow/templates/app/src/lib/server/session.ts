import type { Cookies } from "@sveltejs/kit";

const NAME = "__Host-admin-session";

export const readSession = (cookies: Cookies) => cookies.get(NAME);

/** `__Host-` needs secure, path "/", and no domain (FS02). Browsers accept it on http://localhost too. */
export function writeSession(cookies: Cookies, token: string, expiresAt: Date) {
  cookies.set(NAME, token, {
    path: "/",
    httpOnly: true,
    secure: true,
    sameSite: "lax",
    expires: expiresAt,
  });
}

export const clearSession = (cookies: Cookies) => cookies.delete(NAME, { path: "/", secure: true });
