import HouseIcon from "@lucide/svelte/icons/house";
import { expect, test } from "vitest";
import { isWithin, NAVIGATION, pageLabel, shortcuts, visibleNavigation } from "#lib/navigation.ts";

const nobody = { permissions: [], references: [] };

test("lists only the pages that exist", () => {
  expect(
    visibleNavigation(nobody).flatMap((group) => group.items.map((item) => item.href)),
  ).toEqual(["/"]);
});

const reader = { permissions: ["admin_accounts:read"], references: [] };

test("shows the accounts of Platform with the key only", () => {
  const platform = visibleNavigation(reader).find((group) => group.label === "Platform");
  expect(platform?.items.map((item) => [item.label, item.href])).toContainEqual([
    "Akun admin",
    "/accounts",
  ]);
  expect(NAVIGATION.length).toBeGreaterThan(1);
});

test("shows Organisasi in Platform with the key only", () => {
  const orgReader = { permissions: ["admin_org:read"], references: [] };
  const platform = visibleNavigation(orgReader).find((group) => group.label === "Platform");
  expect(platform?.items.map((item) => item.href)).toEqual(["/organization"]);
});

test("gives a shortcut per visible area, after the own account", () => {
  expect(shortcuts(nobody).map((item) => item.label)).toEqual(["Akun saya"]);
  expect(shortcuts(reader).map((item) => item.href)).toEqual(["/account", "/accounts"]);
  for (const item of shortcuts(reader)) expect(item.help).toBeTruthy();
});

test.each([
  ["/accounts", "/accounts", true],
  ["/accounts/0197b1c2", "/accounts", true],
  ["/accounts-old", "/accounts", false],
  ["/accounts", "/", false],
  ["/", "/", true],
])("%s is within %s: %s", (path, href, expected) => {
  expect(isWithin(path, { href })).toBe(expected);
});

test("hides an item and an empty group without the permission", () => {
  const item = { label: "Akun admin", href: "/accounts", icon: HouseIcon };
  const groups = [{ items: [{ ...item, operation: "GET /admin/accounts" as const }] }];
  expect(visibleNavigation(nobody, groups)).toEqual([]);
  const reader = { permissions: ["admin_accounts:read"], references: [] };
  expect(visibleNavigation(reader, groups)).toEqual(groups);
});

test.each([
  ["/", "Beranda"],
  ["/account", "Akun saya"],
  ["/accounts", "Akun admin"],
  ["/accounts/0197b1c2", "Akun admin"],
  ["/organization", "Organisasi"],
  ["/other", undefined],
])("names the page %s %s", (path, label) => {
  expect(pageLabel(path)).toBe(label);
});
