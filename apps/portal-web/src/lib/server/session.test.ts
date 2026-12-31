import { describe, expect, test } from "vitest";
import { cookieJar } from "#lib/testing/fake.ts";
import { broughtSession, clearSession, readSession, readTheme, writeSession } from "./session.ts";

const expires = new Date("2026-12-31T00:00:00Z");
const attributes = { path: "/", httpOnly: true, secure: true, sameSite: "lax", expires };

describe("__Host-portal-session", () => {
  test("is written with the attributes and the lifetime of the API", () => {
    const jar = cookieJar();
    writeSession(jar, "secret", expires);
    expect(jar.written).toEqual([
      { name: "__Host-portal-session", value: "secret", options: attributes },
    ]);
    expect(readSession(jar)).toBe("secret");
  });

  test("is cleared with a path and secure", () => {
    const jar = cookieJar({ "__Host-portal-session": "secret" });
    clearSession(jar);
    expect(jar.deleted).toEqual([
      { name: "__Host-portal-session", options: { path: "/", secure: true } },
    ]);
    expect(readSession(jar)).toBeUndefined();
  });
});

test.each([
  ["dark", "dark"],
  ["light", "light"],
  ['"><script>', ""],
])("only a known theme is read: %s", (cookie, theme) => {
  expect(readTheme(cookieJar({ theme: cookie }))).toBe(theme);
});

test.each([
  [null, false],
  ["theme=dark", false],
  ["a=1; __Host-portal-session=token", true],
  ["x__Host-portal-session=token", false],
  ["__Host-admin-session=token", false],
])("a request with the cookie %s brought a session: %s", (cookie, brought) => {
  const request = new Request("http://localhost/", { headers: cookie ? { cookie } : {} });
  expect(broughtSession(request)).toBe(brought);
});
