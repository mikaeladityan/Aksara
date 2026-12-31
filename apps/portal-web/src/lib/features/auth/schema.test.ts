import { expect, test } from "vitest";
import { confirmForm, loginForm, noticeReason, registerForm, resetForm } from "./schema.ts";

const issues = (result: { success: boolean; error?: { issues: { path: PropertyKey[] }[] } }) =>
  result.error?.issues.map((issue) => issue.path.join(".")) ?? [];

test("the sign-in takes any password up to 128, not the policy of a new one", () => {
  expect(loginForm.safeParse({ email: "budi@example.test", password: "a" }).success).toBe(true);
  expect(issues(loginForm.safeParse({ email: "budi", password: "" }))).toEqual([
    "email",
    "password",
  ]);
});

test("the registration trims the name and limits it to 120 characters (BR2)", () => {
  expect(registerForm.parse({ name: "  Budi ", email: "budi@example.test" }).name).toBe("Budi");
  expect(issues(registerForm.safeParse({ name: " ", email: "budi@example.test" }))).toEqual([
    "name",
  ]);
  const long = { name: "a".repeat(121), email: "budi@example.test" };
  expect(issues(registerForm.safeParse(long))).toEqual(["name"]);
});

test.each([
  ["12 characters", "a".repeat(12), true],
  ["11 characters", "a".repeat(11), false],
  ["129 characters", "a".repeat(129), false],
])("a new password of %s is valid: %s (BR6)", (_, password, valid) => {
  const form = { password, repeat_password: password };
  expect(resetForm.safeParse(form).success).toBe(valid);
  expect(confirmForm.safeParse({ ...form, name: "Budi" }).success).toBe(valid);
});

test("the repeat must be the same", () => {
  const result = resetForm.safeParse({
    password: "a".repeat(12),
    repeat_password: "b".repeat(12),
  });
  expect(issues(result)).toEqual(["repeat_password"]);
  expect(result.error?.issues[0]?.message).toBe("Password tidak sama.");
});

test.each(["ended", "confirmed", "reset", "google_cancelled", "link_expired"])(
  "the notice reason %s is known",
  (reason) => expect(noticeReason.parse(reason)).toBe(reason),
);

test.each(["expired", "<script>", undefined])("the reason %s is dropped", (reason) => {
  expect(noticeReason.parse(reason)).toBeUndefined();
});

test("the confirmation limits the name to 120 characters too, and cuts nothing (BR2)", () => {
  const form = { password: "a".repeat(12), repeat_password: "a".repeat(12) };
  expect(issues(confirmForm.safeParse({ ...form, name: "a".repeat(121) }))).toEqual(["name"]);
  expect(confirmForm.parse({ ...form, name: "a".repeat(120) }).name).toHaveLength(120);
});
