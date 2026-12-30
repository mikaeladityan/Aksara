import { describe, expect, test } from "vitest";
import {
  accountListBody,
  accountSearch,
  createAccountForm,
  editAccountForm,
  moveAccountForm,
  resetPasswordForm,
} from "./schema.ts";

const id = "0197b1c2-0000-7000-8000-000000000002";

describe("accountSearch", () => {
  test("an empty URL gives the defaults", () => {
    expect(accountSearch.parse({})).toEqual({ sort: "name", dir: "asc" });
  });

  test("every bad value falls back", () => {
    const bad = {
      status: "gone",
      role_id: "1",
      sort: "last_login_at",
      dir: "up",
      cursor: "c".repeat(513),
    };
    expect(accountSearch.parse(bad)).toEqual({ sort: "name", dir: "asc" });
  });

  test("keeps good values and drops the search text", () => {
    const good = { status: "suspended", role_id: id, sort: "email", dir: "desc", cursor: "c1" };
    expect(accountSearch.parse({ ...good, q: "budi" })).toEqual(good);
  });
});

describe("accountListBody", () => {
  test("takes the search text", () => {
    expect(accountListBody.parse({ q: " budi " })).toEqual({ q: "budi", sort: "name", dir: "asc" });
  });

  test.each([{ q: "ab" }, { q: "a.b.c" }, { limit: 500 }, "budi", undefined])(
    "refuses %j",
    (body) => {
      expect(accountListBody.safeParse(body).success).toBe(false);
    },
  );
});

const errors = (result: { error?: { issues: { path: PropertyKey[]; message: string }[] } }) =>
  Object.fromEntries(
    result.error?.issues.map(({ path, message }) => [path.join("."), message]) ?? [],
  );

const account = {
  name: "Sari",
  email: "sari@example.test",
  password: "p".repeat(12),
  role_id: id,
};

describe("account forms", () => {
  test("a new account trims the name and keeps the password as typed", () => {
    const password = " pass word 12 ";
    expect(createAccountForm.parse({ ...account, name: " Sari ", password })).toEqual({
      ...account,
      password,
    });
  });

  test("says how to fix each field", () => {
    const bad = { name: " ", email: "sari", password: "p".repeat(11), role_id: "" };
    expect(errors(createAccountForm.safeParse(bad))).toEqual({
      name: "Isi nama.",
      email: "Isi email yang benar, contohnya nama@email.com.",
      password: "Minimal 12 karakter.",
      role_id: "Pilih Jabatan.",
    });
  });

  test("holds the limits of the API", () => {
    const email = `${"a".repeat(64)}@${`${"b".repeat(63)}.`.repeat(3)}test`;
    const bad = { ...account, name: "n".repeat(121), email, password: "p".repeat(129) };
    expect(Object.keys(errors(createAccountForm.safeParse(bad)))).toEqual([
      "name",
      "email",
      "password",
    ]);
  });

  test.each([0, -1, 1.5, "1", undefined])("the version %j is refused", (version) => {
    const edit = { name: "Sari", email: "sari@example.test", version };
    expect(editAccountForm.safeParse(edit).success).toBe(false);
    const move = { role_id: id, reason: "rotasi", version };
    expect(moveAccountForm.safeParse(move).success).toBe(false);
  });

  test("a move and a password reset need a reason", () => {
    expect(errors(moveAccountForm.safeParse({ role_id: id, reason: "ab", version: 1 }))).toEqual({
      reason: "Isi alasan minimal 3 karakter.",
    });
    expect(errors(resetPasswordForm.safeParse({ password: "p".repeat(12), reason: "" }))).toEqual({
      reason: "Isi alasan minimal 3 karakter.",
    });
  });
});
