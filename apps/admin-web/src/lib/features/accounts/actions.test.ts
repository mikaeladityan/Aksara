import { describe, expect, test } from "vitest";
import { access, menuActions } from "./actions.ts";

const target = {
  id: "t",
  status: "active" as const,
  locked: false,
  mfa_enrolled: false,
  live_session_count: 0,
  all_permissions: false,
};
const writer = { id: "a", permissions: ["admin_accounts:write"], references: [] };
const reader = { id: "a", permissions: ["admin_accounts:read"], references: [] };

describe("access", () => {
  test.each([
    ["a writer", writer, target, false, "actions"],
    ["a reader", reader, target, false, "read"],
    ["the own account", writer, { ...target, id: "a" }, true, "own"],
    ["the own account, read only", reader, { ...target, id: "a" }, false, "read"],
    ["a Super Admin target", writer, { ...target, all_permissions: true }, false, "protected"],
    ["a Super Admin actor", writer, { ...target, all_permissions: true }, true, "actions"],
  ])("%s", (_name, actor, account, superAdmin, expected) => {
    expect(access(actor, account, superAdmin)).toBe(expected);
  });
});

describe("menuActions", () => {
  test("offers what applies to an active account", () => {
    expect(menuActions(target)).toEqual(["move", "resetPassword", "suspend"]);
  });

  test("adds the lock, MFA, and session actions when they apply", () => {
    expect(
      menuActions({ ...target, locked: true, mfa_enrolled: true, live_session_count: 2 }),
    ).toEqual(["move", "unlock", "resetPassword", "resetMfa", "endSessions", "suspend"]);
  });

  test("offers to reactivate a suspended account", () => {
    expect(menuActions({ ...target, status: "suspended" }).at(-1)).toBe("reactivate");
  });
});
