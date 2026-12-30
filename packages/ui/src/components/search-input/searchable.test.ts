import { describe, expect, test } from "vitest";
import { isSearchable } from "./searchable.ts";

describe("isSearchable", () => {
  test.each([
    ["ab", false],
    ["abc", true],
    ["a b c", false],
    ["!!!", false],
    ["a.b", false],
    ["éàü", true],
    [" abc ", true],
    ["123", true],
    ["", false],
    ["a".repeat(100), true],
    ["a".repeat(101), false],
  ])("%j is %j", (text, expected) => {
    expect(isSearchable(text)).toBe(expected);
  });
});
