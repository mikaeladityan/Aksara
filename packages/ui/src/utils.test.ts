import { expect, test } from "vitest";
import { cn } from "./utils.ts";

test("a later class replaces an earlier one of the same kind", () => {
  expect(cn("h-10 px-3", false, ["h-9"])).toBe("px-3 h-9");
});

test("the 10px size and a text color both stay", () => {
  expect(cn("text-[10px] text-muted-foreground")).toBe("text-[10px] text-muted-foreground");
});
