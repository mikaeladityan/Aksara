import { describe, expect, test } from "vitest";
import { cookieJar } from "#lib/testing/fake.ts";
import {
  broughtSession,
  clearChallenge,
  clearSession,
  readChallenge,
  readSession,
  readSidebar,
  writeChallenge,
  writePreferences,
  writeSession,
} from "./session.ts";

const expires = new Date("2026-12-31T00:00:00Z");
const attributes = { path: "/", httpOnly: true, secure: true, sameSite: "lax", expires };

describe.each([
  ["__Host-admin-session", writeSession, readSession, clearSession],
  ["__Host-admin-mfa", writeChallenge, readChallenge, clearChallenge],
])("%s", (name, write, read, clear) => {
  test("is written with the attributes and the lifetime of the API", () => {
    const jar = cookieJar();
    write(jar, "secret", expires);
    expect(jar.written).toEqual([{ name, value: "secret", options: attributes }]);
    expect(read(jar)).toBe("secret");
  });

  test("is cleared with a path and secure", () => {
    const jar = cookieJar({ [name]: "secret" });
    clear(jar);
    expect(jar.deleted).toEqual([{ name, options: { path: "/", secure: true } }]);
    expect(read(jar)).toBeUndefined();
  });
});

describe("preferences", () => {
  const options = {
    path: "/",
    httpOnly: true,
    secure: true,
    sameSite: "lax",
    maxAge: 31_536_000,
  };

  test("writes each chosen one for a year", () => {
    const jar = cookieJar();
    writePreferences(jar, { theme: "dark", sidebar: "collapsed" });
    expect(jar.written).toEqual([
      { name: "theme", value: "dark", options },
      { name: "sidebar", value: "collapsed", options },
    ]);
  });

  test("the system theme deletes the cookie", () => {
    const jar = cookieJar({ theme: "dark" });
    writePreferences(jar, { theme: "system" });
    expect(jar.deleted).toEqual([{ name: "theme", options: { path: "/", secure: true } }]);
    expect(jar.written).toEqual([]);
  });

  test.each([
    [{}, "open"],
    [{ sidebar: "collapsed" }, "collapsed"],
    [{ sidebar: "x" }, "open"],
  ])("%o reads the sidebar as %s", (cookies, sidebar) => {
    expect(readSidebar(cookieJar(cookies as Record<string, string>))).toBe(sidebar); // reason: test input
  });
});

test.each([
  [null, false],
  ["theme=dark", false],
  ["a=1; __Host-admin-session=token", true],
  ["x__Host-admin-session=token", false],
])("a request with the cookie %s brought a session: %s", (cookie, brought) => {
  const request = new Request("http://localhost/", { headers: cookie ? { cookie } : {} });
  expect(broughtSession(request)).toBe(brought);
});
