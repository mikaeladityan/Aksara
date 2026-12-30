import { expect, test } from "vitest";
import { accountQuery } from "./list-url.ts";
import { accountSearch } from "./schema.ts";

const search = accountSearch.parse({});

test("leaves the default sort out of the URL", () => {
  expect(accountQuery(search)).toBe("");
});

test("keeps the filters, another sort, and the cursor", () => {
  expect(accountQuery({ ...search, status: "active", dir: "desc", cursor: "abc" })).toBe(
    "status=active&dir=desc&cursor=abc",
  );
});

test("never holds a search text", () => {
  expect(accountQuery({ ...search, q: "budi" } as never)).toBe(""); // reason: a wrong caller
});
