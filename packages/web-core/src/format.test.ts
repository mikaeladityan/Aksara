import { expect, test } from "vitest";
import { formatDate, formatDateTime, formatRelativeMinutes } from "./format.ts";

test.each([
  ["2026-12-30T10:45:00Z", "30 Des 2026, 17.45"],
  ["2026-12-31T17:05:00Z", "1 Jan 2027, 00.05"],
])("%s is %s in Jakarta", (iso, expected) => {
  expect(formatDateTime(iso)).toBe(expected);
});

test.each([
  [0, "1 menit"],
  [1, "1 menit"],
  [60, "1 menit"],
  [61, "2 menit"],
  [900, "15 menit"],
])("%i seconds are %s", (seconds, expected) => {
  expect(formatRelativeMinutes(seconds)).toBe(expected);
});

test("a date alone is the day in Jakarta", () => {
  expect(formatDate("2026-12-31T17:05:00Z")).toBe("1 Jan 2027");
});
