import { expect, test } from "vitest";
import { accountDetailOptions, accountKeys, accountListOptions } from "./queries.ts";

test("the keys start with the prefix, and only the list holds the search", () => {
  const search = { sort: "name", dir: "asc", q: "budi" } as const;
  expect(accountKeys.all).toEqual(["accounts"]);
  expect(accountListOptions(search).queryKey).toEqual(["accounts", "list", search]);
  expect(accountDetailOptions("a1").queryKey).toEqual(["accounts", "detail", "a1"]);
});
