// The one path for a Lembaga that is gone, for every page of it (ui.md → Messages).
import { expect, test, vi } from "vitest";
import { leaveIfGone } from "./tenant-gone.ts";

test.each(["not_a_member", "no_active_tenant"])("%s opens the home page with its text", (code) => {
  const changeTenant = vi.fn(async () => {});
  expect(leaveIfGone(code, changeTenant)).toBe(true);
  expect(changeTenant).toHaveBeenCalledWith("/", "Lembaga ini sudah tidak bisa Anda buka.");
});

test.each(["tenant_changed", "stale_version", "forbidden", undefined])("%s stays", (code) => {
  const changeTenant = vi.fn(async () => {});
  expect(leaveIfGone(code, changeTenant)).toBe(false);
  expect(changeTenant).not.toHaveBeenCalled();
});
