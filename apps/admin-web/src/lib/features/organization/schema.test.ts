import { describe, expect, test } from "vitest";
import {
  createDivisionForm,
  deletePositionForm,
  editPositionForm,
  optionsQuery,
  organizationSearch,
  permissionForm,
  positionForm,
  positionOrderForm,
  roleForm,
  setPermissionsForm,
  updateDivisionForm,
  updatePositionForm,
} from "./schema.ts";

const id = "0197b1c2-0000-7000-8000-000000000001";

describe("organizationSearch", () => {
  test("an empty URL shows the chart without a sheet", () => {
    expect(organizationSearch.parse({})).toEqual({ tab: "chart" });
  });

  test("every bad value falls back", () => {
    expect(organizationSearch.parse({ tab: "roles", division: "1", role: "x" })).toEqual({
      tab: "chart",
    });
  });

  test("keeps the tab and the open sheet, never a search text", () => {
    expect(organizationSearch.parse({ tab: "positions", q: "sari" })).toEqual({
      tab: "positions",
    });
    expect(organizationSearch.parse({ division: id })).toEqual({ tab: "chart", division: id });
    expect(organizationSearch.parse({ role: id })).toEqual({ tab: "chart", role: id });
  });
});

describe("the options query", () => {
  test("takes a search text or ids", () => {
    expect(optionsQuery.parse({})).toEqual({});
    expect(optionsQuery.parse({ q: "keu" })).toEqual({ q: "keu" });
    expect(optionsQuery.parse({ ids: `${id},${id}` })).toEqual({ ids: `${id},${id}` });
  });

  test.each([
    { q: "ab" },
    { ids: "1" },
    { ids: `${id},` },
    { ids: Array(21).fill(id).join(",") },
    { q: "keu", ids: id },
    { limit: "5" },
  ])("refuses %j", (query) => {
    expect(optionsQuery.safeParse(query).success).toBe(false);
  });
});

describe("forms", () => {
  test("a Division name is trimmed, needed, and at most 100 characters", () => {
    expect(createDivisionForm.parse({ name: " Keuangan ", parent_id: null })).toEqual({
      name: "Keuangan",
      parent_id: null,
    });
    expect(createDivisionForm.parse({ name: "Keuangan" }).parent_id).toBe(null);
    expect(createDivisionForm.safeParse({ name: "  " }).success).toBe(false);
    expect(createDivisionForm.safeParse({ name: "n".repeat(101) }).success).toBe(false);
    expect(createDivisionForm.safeParse({ name: "A", parent_id: "1" }).success).toBe(false);
  });

  test("a change needs the version", () => {
    const change = { name: "Keuangan", parent_id: id, version: 2 };
    expect(updateDivisionForm.parse(change)).toEqual(change);
    expect(updateDivisionForm.safeParse({ ...change, version: 0 }).success).toBe(false);
    expect(updateDivisionForm.safeParse({ ...change, version: undefined }).success).toBe(false);
    const position = { name: "Staf", is_cross_division: true, version: 1 };
    expect(updatePositionForm.parse(position)).toEqual(position);
    expect(updatePositionForm.safeParse({ ...position, version: "1" }).success).toBe(false);
  });

  test("a new position has a switch, and a Jabatan has both ids", () => {
    expect(positionForm.parse({ name: "Staf" })).toEqual({
      name: "Staf",
      is_cross_division: false,
    });
    expect(roleForm.parse({ division_id: id, position_id: id })).toEqual({
      division_id: id,
      position_id: id,
    });
    expect(roleForm.safeParse({ division_id: id, position_id: "" }).success).toBe(false);
  });

  test("an order names each Position with its version, at most 100", () => {
    const entry = { id, version: 1 };
    expect(positionOrderForm.parse({ positions: [entry] })).toEqual({ positions: [entry] });
    expect(positionOrderForm.safeParse({ positions: [{ id: "1", version: 1 }] }).success).toBe(
      false,
    );
    expect(positionOrderForm.safeParse({ positions: Array(101).fill(entry) }).success).toBe(false);
  });

  test("a key set needs a reason and the version", () => {
    const set = { permissions: ["admin_org:read"], reason: "tugas baru", version: 1 };
    expect(permissionForm.parse(set)).toEqual(set);
    expect(permissionForm.safeParse({ ...set, reason: "" }).success).toBe(false);
    expect(permissionForm.safeParse({ ...set, version: undefined }).success).toBe(false);
    expect(permissionForm.safeParse({ ...set, permissions: ["a".repeat(101)] }).success).toBe(
      false,
    );
    expect(permissionForm.safeParse({ ...set, permissions: Array(65).fill("a") }).success).toBe(
      false,
    );
  });
});

test("the Position and key set forms name their record", () => {
  const edit = { id, name: "Staf", is_cross_division: false, version: 1 };
  expect(editPositionForm.parse(edit)).toEqual(edit);
  expect(editPositionForm.safeParse({ ...edit, id: "1" }).success).toBe(false);
  expect(deletePositionForm.parse({ id })).toEqual({ id });
  expect(deletePositionForm.safeParse({}).success).toBe(false);
  const set = { id, permissions: [], reason: "tugas", version: 1 };
  expect(setPermissionsForm.parse(set)).toEqual(set);
  expect(setPermissionsForm.safeParse({ ...set, id: "1" }).success).toBe(false);
});
