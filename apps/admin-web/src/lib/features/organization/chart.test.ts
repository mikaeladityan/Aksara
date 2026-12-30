import { describe, expect, test } from "vitest";
import {
  chartUrl,
  divisionSheetId,
  moduleAccess,
  positionChoices,
  stepZoom,
  treeRows,
} from "./chart.ts";

test("zoom moves in steps of 10 between 50 and 100", () => {
  expect(stepZoom(100, 1)).toBe(100);
  expect(stepZoom(100, -1)).toBe(90);
  expect(stepZoom(50, -1)).toBe(50);
});

test("the URL holds the open sheet, or the tab, never both sheets", () => {
  expect(chartUrl({})).toBe("organization");
  expect(chartUrl({ tab: "positions" })).toBe("organization?tab=positions");
  expect(chartUrl({ division: "a" })).toBe("organization?division=a");
  expect(chartUrl({ role: "b", division: "a" })).toBe("organization?role=b");
});

describe("divisionSheetId", () => {
  const divisions = [{ id: "d1", roles: [{ id: "r1" }] }];

  test("finds the Division of an open sheet", () => {
    expect(divisionSheetId(divisions, "role", "r1")).toBe("d1");
    expect(divisionSheetId(divisions, "division", "d1")).toBe("d1");
  });

  test("an unknown id is gone", () => {
    expect(divisionSheetId(divisions, "role", "r9")).toBeUndefined();
    expect(divisionSheetId(divisions, "division", "d9")).toBeUndefined();
  });
});

test("the tree holds the active Divisions only", () => {
  const rows = [
    { id: "a", parent_id: null, name: "A", status: "active" as const },
    { id: "b", parent_id: "a", name: "B", status: "inactive" as const },
  ];
  expect(treeRows(rows).map((row) => row.id)).toEqual(["a"]);
});

describe("positionChoices", () => {
  const positions = [
    { id: "p1", name: "Manager", rank: 1, is_system: false },
    { id: "p2", name: "Staff", rank: 2, is_system: false },
    { id: "p3", name: "Super Admin", rank: null, is_system: true },
  ];
  const division = { roles: [{ position: { id: "p1" } }] };

  test("leaves out the used and the system Posisi", () => {
    expect(positionChoices(positions, division, "")).toEqual([{ id: "p2", label: "Staff" }]);
  });

  test("filters by name, whatever the case", () => {
    expect(positionChoices(positions, division, "STA")).toHaveLength(1);
    expect(positionChoices(positions, division, "man")).toHaveLength(0);
  });
});

test("the access of a Jabatan is one count per module with a key", () => {
  const groups = [
    { module: "admin_accounts", keys: ["admin_accounts:read", "admin_accounts:write"] },
    { module: "admin_org", keys: ["admin_org:read", "admin_org:write"] },
  ];
  expect(moduleAccess(groups, ["admin_accounts:read", "admin_accounts:write"])).toEqual([
    { module: "admin_accounts", label: "Akun admin", count: 2, total: 2 },
  ]);
  expect(moduleAccess(groups, [])).toEqual([]);
});
