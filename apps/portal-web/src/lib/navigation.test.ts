import HouseIcon from "@lucide/svelte/icons/house";
import { expect, test } from "vitest";
import { activeTenant, TENANT_A } from "#lib/testing/tenants.ts";
import { navigation, pageLabel, type TenantItem } from "./navigation.ts";

const items: TenantItem[] = [
  { label: "Profil Lembaga", href: "/lembaga", icon: HouseIcon },
  {
    label: "Anggota",
    href: "/lembaga/members",
    icon: HouseIcon,
    operation: "GET /portal/tenant/members",
  },
];
const labels = (active: Parameters<typeof navigation>[0], list = items) =>
  navigation(active, list).map((group) => [group.label, group.items.map((item) => item.label)]);

test("without an active Lembaga there is no group Lembaga", () => {
  expect(labels(null)).toEqual([[undefined, ["Beranda"]]]);
});

test.each([
  [[], ["Profil Lembaga"]],
  [["members:read"], ["Profil Lembaga", "Anggota"]],
] as const)("the keys %o show %o", (keys, expected) => {
  expect(labels(activeTenant(TENANT_A, [...keys]))).toEqual([
    [undefined, ["Beranda"]],
    ["Lembaga", expected],
  ]);
});

// "Only pages that exist": T12 adds its item.
test("a group without an item does not show", () => {
  expect(labels(activeTenant(TENANT_A), [])).toEqual([[undefined, ["Beranda"]]]);
});

test("the top bar knows the page of an item of the Lembaga", () => {
  expect(pageLabel("/", items)).toBe("Beranda");
  expect(pageLabel("/lembaga/members", items)).toBe("Anggota");
});

test("an active Lembaga has its profile in the sidebar and in the top bar", () => {
  expect(navigation(activeTenant(TENANT_A))[1]?.items.map((item) => item.href)).toEqual([
    "/lembaga",
  ]);
  expect(pageLabel("/lembaga")).toBe("Profil Lembaga");
});

test("the top bar names the page of an invitation", () => {
  expect(pageLabel("/invitations/0197b1c2-0000-7000-8000-0000000000dd", items)).toBe("Undangan");
});
