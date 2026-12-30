import { expect, test } from "vitest";
import { themeOfClass } from "./theme.ts";

test.each([
  ["dark", "dark"],
  ["light", "light"],
  ["", "system"],
  ["other dark", "dark"],
])("the class %j of <html> gives %s", (classes, expected) => {
  expect(themeOfClass(classes)).toBe(expected);
});
