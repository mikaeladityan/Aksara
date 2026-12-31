import { expect, test } from "vitest";
import { isRefusal } from "./action-submit.ts";

test.each([
  [409, "invitation_ended", true],
  [429, "rate_limited", true],
  [403, "forbidden", true],
  [409, "idempotency_in_progress", false],
  [500, "internal", false],
  [503, "service_unavailable", false],
  [504, "timeout", false],
  [undefined, undefined, false],
])("%s %s is a refusal: %s (FS09)", (status, code, refusal) => {
  expect(isRefusal(status, code)).toBe(refusal);
});
