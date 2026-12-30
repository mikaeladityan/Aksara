import { expect, test } from "vitest";
import { recordMoved } from "./record-moved.ts";

test.each([
  ["invalid_state", true],
  ["stale_version", true],
  ["last_super_admin", false],
  ["own_account", false],
  ["internal", false],
  [undefined, false],
])("BR23: %s asks for a new read of the record: %s", (code, expected) => {
  expect(recordMoved(code)).toBe(expected);
});
