import { describe, expect, test } from "vitest";
import { changed, move, moveRow, orderState } from "./rank.ts";

test.each([
  ["b", -1, ["b", "a", "c"]],
  ["b", 1, ["a", "c", "b"]],
  ["a", -1, ["a", "b", "c"]],
  ["c", 1, ["a", "b", "c"]],
  ["x", 1, ["a", "b", "c"]],
] as const)("move %s by %d", (id, step, expected) => {
  const ids = ["a", "b", "c"];
  expect(move(ids, id, step)).toEqual(expected);
  expect(ids).toEqual(["a", "b", "c"]);
});

test("a draft differs from the stored order only when the order differs", () => {
  expect(changed(["a", "b"], ["a", "b"])).toBe(false);
  expect(changed(["a", "b"], ["b", "a"])).toBe(true);
  expect(changed(["a"], ["a", "b"])).toBe(true);
});

const rows = [
  { id: "a", version: 1, name: "A" },
  { id: "b", version: 2, name: "B" },
  { id: "c", version: 1, name: "C" },
];

test("moveRow moves the row and keeps its data", () => {
  expect(moveRow(rows, "b", -1).map(({ name }) => name)).toEqual(["B", "A", "C"]);
  expect(moveRow(rows, "a", -1)).toEqual(rows);
});

describe("orderState", () => {
  const moved = moveRow(rows, "b", -1);

  test("no draft and a draft in the stored order are not dirty", () => {
    expect(orderState(rows, undefined)).toEqual({ dirty: false, behind: false });
    expect(orderState(rows, [...rows])).toEqual({ dirty: false, behind: false });
  });

  test("a moved draft is dirty", () => {
    expect(orderState(rows, moved)).toEqual({ dirty: true, behind: false });
  });

  test.each([
    ["a new version", rows.map((row) => (row.id === "c" ? { ...row, version: 2 } : row))],
    ["another row", [...rows, { id: "d", version: 1, name: "D" }]],
    ["a row less", rows.slice(0, 2)],
  ])("%s elsewhere puts a dirty draft behind", (_, stored) => {
    expect(orderState(stored, moved)).toEqual({ dirty: true, behind: true });
  });
});
