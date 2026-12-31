// The state of the members page in the URL (ui.md → List state). No name and no email goes into it (FS11).
import { expect, test } from "vitest";
import { membersQuery } from "./list-url.ts";
import { memberSearch } from "./schema.ts";

test("a default stays out of the URL", () => {
  expect(membersQuery({ tab: "members" })).toBe("");
  expect(membersQuery({ tab: "invitations", cursor: "c1" })).toBe("tab=invitations&cursor=c1");
  expect(membersQuery({ tab: "members", role: "teacher" })).toBe("role=teacher");
});

test("a bad value falls back, and an unknown key is dropped", () => {
  expect(memberSearch.parse({ tab: "x", role: "boss", email: "a@b.test" })).toEqual({
    tab: "members",
  });
});
