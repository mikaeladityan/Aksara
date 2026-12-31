import { describe, expect, test } from "vitest";
import { leaveStep } from "./leave.ts";

const page = (path: string) => ({ url: new URL(`http://localhost${path}`) });

describe("leaveStep", () => {
  test.each([
    ["nothing changed", false, page("/"), false, "pass"],
    ["a draft and another page", true, page("/"), false, "ask"],
    ["a draft and a closing tab", true, null, true, "browser"],
    ["a session that ended drops the draft", true, page("/login?reason=ended"), false, "pass"],
    ["Back to the sign-in", true, page("/login"), false, "ask"],
    ["the sign-in with another reason", true, page("/login?reason=reset"), false, "ask"],
    ["another page with that reason", true, page("/?reason=ended"), false, "ask"],
  ] as const)("%s", (_, dirty, to, willUnload, expected) => {
    expect(leaveStep({ dirty, to, willUnload })).toBe(expected);
  });
});
