import { expect, test } from "vitest";
import { actorBody } from "#lib/testing/fake.ts";
import { dueStep } from "./setup.ts";

test.each([
  [true, false, "password"],
  [true, true, "password"],
  [false, false, "mfa"],
  [false, true, null],
])("password reset %s, mfa %s is step %s", (password_reset_required, mfa_enrolled, step) => {
  expect(dueStep({ ...actorBody, password_reset_required, mfa_enrolled })).toBe(step);
});
