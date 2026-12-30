import { afterEach, expect, test, vi } from "vitest";
import { keepTypedPassword, temporaryPassword } from "./temporary-password.ts";

afterEach(() => vi.restoreAllMocks());

test("is 4 groups of 4 characters without look-alikes", () => {
  const all = Array.from({ length: 1000 }, temporaryPassword);
  for (const password of all) {
    expect(password).toMatch(/^([A-HJ-NP-Za-km-z2-9]{4}-){3}[A-HJ-NP-Za-km-z2-9]{4}$/);
  }
  expect(new Set(all).size).toBe(1000);
});

test("draws again for a byte that would favor a character", () => {
  let calls = 0;
  vi.spyOn(crypto, "getRandomValues").mockImplementation((array) => {
    // 228 is the first byte above the last full run of the 57 characters.
    (array as Uint8Array).fill(calls++ === 0 ? 228 : 57); // reason: the generator asks for bytes
    return array;
  });
  expect(temporaryPassword()).toBe("AAAA-AAAA-AAAA-AAAA");
  expect(calls).toBeGreaterThan(1);
});

test.each([
  ["", "typed-secret-12", "typed-secret-12"],
  ["", undefined, ""],
])("the answer blanks the password %j; the form keeps what was typed %s", (sent, typed, kept) => {
  const data = { password: sent };
  keepTypedPassword(data, typed);
  expect(data.password).toBe(kept);
});
