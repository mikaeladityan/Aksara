import { describe, expect, test } from "vitest";
import { leaveStep } from "./leave.ts";

const page = (path: string) => ({ url: new URL(`http://localhost${path}`) });

describe("leaveStep", () => {
  test.each([
    ["nothing changed", false, page("/"), false, false, "pass"],
    ["nothing changed and Back to the sign-in", false, page("/login"), true, false, "pass"],
    ["a draft and another page", true, page("/"), false, false, "ask"],
    ["a draft and Back to another page", true, page("/"), true, false, "ask"],
    ["a draft and a closing tab", true, null, false, true, "browser"],
    ["a session that ended", true, page("/login?reason=ended"), false, false, "pass"],
    ["a sign-out", true, page("/login"), false, false, "pass"],
    ["Back to the sign-in", true, page("/login"), true, false, "ask"],
    [
      "Back to the sign-in of an ended session",
      true,
      page("/login?reason=ended"),
      true,
      false,
      "ask",
    ],
  ] as const)("%s", (_, dirty, to, back, willUnload, expected) => {
    expect(leaveStep({ dirty, to, back, willUnload })).toBe(expected);
  });
});
