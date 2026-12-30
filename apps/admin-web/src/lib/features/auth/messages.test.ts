import { expect, test } from "vitest";
import { tooMany } from "./messages.ts";

test.each([
  [1, "Terlalu banyak percobaan. Coba lagi dalam 1 menit."],
  [61, "Terlalu banyak percobaan. Coba lagi dalam 2 menit."],
  [undefined, "Terlalu banyak percobaan. Coba lagi nanti."],
])("a wait of %s seconds", (seconds, expected) => {
  expect(tooMany(seconds)).toBe(expected);
});
