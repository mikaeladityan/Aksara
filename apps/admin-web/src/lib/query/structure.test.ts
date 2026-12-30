import { expect, test } from "vitest";
import { structureKeys } from "./structure.ts";

test("a change of the structure refreshes every view that shows it", () => {
  expect(structureKeys).toEqual([
    ["organization"],
    ["positions"],
    ["roles"],
    ["options", "role"],
    ["accounts"],
  ]);
});
