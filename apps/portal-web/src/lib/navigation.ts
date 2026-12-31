import { can, type Operation } from "@aksara/api-client";
import Building2Icon from "@lucide/svelte/icons/building-2";
import HouseIcon from "@lucide/svelte/icons/house";
import UsersIcon from "@lucide/svelte/icons/users";
import type { Component } from "svelte";

export type NavItem = { label: string; href: string; icon: Component };
export type NavGroup = { label?: string; items: NavItem[] };

/** Only pages that exist. */
export const NAVIGATION: NavGroup[] = [
  { items: [{ label: "Beranda", href: "/", icon: HouseIcon }] },
];

/** True for the page of an item and for its sub-pages. The home page has no sub-pages. */
export const isWithin = (pathname: string, { href }: Pick<NavItem, "href">) =>
  pathname === href || (href !== "/" && pathname.startsWith(`${href}/`));

/** The page that opens after a switch, and after a sign-in with an active Lembaga. */
export const TENANT_HOME: "/" | "/lembaga" = "/lembaga";

/** A page of the active Lembaga. Without `operation` every member sees it. */
export type TenantItem = NavItem & { operation?: Operation };

/** Only pages that exist. */
export const TENANT_ITEMS: TenantItem[] = [
  { label: "Profil Lembaga", href: "/lembaga", icon: Building2Icon },
  {
    label: "Anggota",
    href: "/lembaga/members",
    icon: UsersIcon,
    operation: "GET /portal/tenant/members",
  },
];

/** The group "Lembaga" shows with an active Lembaga, and holds what its keys open (ui.md → Sidebar). */
export function navigation(
  active: { permissions: readonly string[] } | null,
  items: TenantItem[] = TENANT_ITEMS,
): NavGroup[] {
  if (!active) return NAVIGATION;
  const grants = { permissions: active.permissions, references: [] };
  const open = items.filter(({ operation }) => !operation || can(grants, operation));
  return open.length > 0 ? [...NAVIGATION, { label: "Lembaga", items: open }] : NAVIGATION;
}

/** Pages without a sidebar item: the own account (DS-L06) and one invitation. */
const MENU_PAGES = [
  { label: "Akun saya", href: "/account" },
  { label: "Undangan", href: "/invitations" },
];

/** The item of the page. "/lembaga/members" is within "/lembaga" too, so the longest one wins. */
export const currentItem = <T extends Pick<NavItem, "href">>(pathname: string, items: T[]) =>
  items
    .filter((item) => isWithin(pathname, item))
    .toSorted((a, b) => b.href.length - a.href.length)[0];

export const pageLabel = (pathname: string, items: TenantItem[] = TENANT_ITEMS) =>
  currentItem(pathname, [...NAVIGATION.flatMap((group) => group.items), ...items, ...MENU_PAGES])
    ?.label;
