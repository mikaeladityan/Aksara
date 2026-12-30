import { describe, expect, test } from "vitest";
import { leaveStep } from "./leave.ts";

const page = (pathname: string) => ({ url: new URL(`http://localhost${pathname}`) });

describe("leaveStep", () => {
  test.each([
    ["nothing changed", false, page("/"), false, "pass"],
    ["a draft and another page", true, page("/"), false, "ask"],
    ["a draft and a closing tab", true, null, true, "browser"],
    ["a session that ended drops the draft", true, page("/login"), false, "pass"],
  ] as const)("%s", (_, dirty, to, willUnload, expected) => {
    expect(leaveStep({ dirty, to, willUnload })).toBe(expected);
  });
});
