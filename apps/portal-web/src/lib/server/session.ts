import type { Cookies } from "@sveltejs/kit";
import { z } from "zod";
import type { Preferences } from "#lib/components/shell/preferences.ts";

// The only file that names a cookie (FS02).
const SESSION = "__Host-portal-session";
const GOOGLE_FLOW = "__Host-portal-google";
const GOOGLE_LINK = "__Host-portal-link";
const STEP_MS = 10 * 60_000;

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

// The two short steps of the Google sign-in (ui.md → BFF behavior). Each cookie is input of the browser.
const flowValue = z.object({ flow_token: z.string().min(1), redirect: z.string() });
const linkValue = z.object({ challenge_token: z.string().min(1), email: z.string().min(1) });

function readJson<T>(cookies: Cookies, name: string, schema: z.ZodType<T>): T | null {
  try {
    return schema.safeParse(JSON.parse(cookies.get(name) ?? "")).data ?? null;
  } catch {
    return null; // no cookie, or not JSON
  }
}
const writeStep = (cookies: Cookies, name: string, value: object) =>
  write(cookies, name, JSON.stringify(value), new Date(Date.now() + STEP_MS));

export const writeGoogleFlow = (cookies: Cookies, flow: z.infer<typeof flowValue>) =>
  writeStep(cookies, GOOGLE_FLOW, flow);

/** Reads and deletes: a flow works once, also when the person cancelled at Google. */
export function takeGoogleFlow(cookies: Cookies) {
  const flow = readJson(cookies, GOOGLE_FLOW, flowValue);
  clear(cookies, GOOGLE_FLOW);
  return flow;
}

export const readGoogleLink = (cookies: Cookies) => readJson(cookies, GOOGLE_LINK, linkValue);
export const writeGoogleLink = (cookies: Cookies, link: z.infer<typeof linkValue>) =>
  writeStep(cookies, GOOGLE_LINK, link);
export const clearGoogleLink = (cookies: Cookies) => clear(cookies, GOOGLE_LINK);

/** A sign-in or a sign-out ends both steps: the next person on this computer must not find them. */
export function clearGoogleSteps(cookies: Cookies) {
  clearGoogleLink(cookies);
  clear(cookies, GOOGLE_FLOW);
}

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
