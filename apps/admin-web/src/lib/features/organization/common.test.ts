import { describe, expect, test } from "vitest";
import { isSearchable, reasonForm, searchText } from "./common.ts";

describe("search text (BR12a)", () => {
  // The case table of crates/platform/src/search.rs.
  test.each([
    ["ab", false],
    ["!!!", false],
    ["a.b", false],
    ["ñ.ñ", false],
    ["abc", true],
    ["%abc", true],
    ["a_bcd", true],
    ["Ñoño", true],
    ["ابت", true],
    ["  abc  ", true],
  ])("%j", (text, ok) => {
    expect(isSearchable(text)).toBe(ok);
    expect(searchText.safeParse(text).success).toBe(ok);
  });

  test("is trimmed and holds at most 100 characters", () => {
    expect(searchText.parse("  abc  ")).toBe("abc");
    expect(searchText.safeParse("a".repeat(100)).success).toBe(true);
    expect(searchText.safeParse("a".repeat(101)).success).toBe(false);
  });
});

test.each([
  ["ab", false],
  ["   ab   ", false],
  ["abc", true],
  ["a".repeat(500), true],
  ["a".repeat(501), false],
])("a reason of %j", (reason, ok) => {
  expect(reasonForm.safeParse({ reason }).success).toBe(ok);
});
