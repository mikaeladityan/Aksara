import HouseIcon from "@lucide/svelte/icons/house";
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

/** Own-account pages sit in the account menu, not in the sidebar (DS-L06). */
const MENU_PAGES = [{ label: "Akun saya", href: "/account" }];

export const pageLabel = (pathname: string) =>
  [...NAVIGATION.flatMap((group) => group.items), ...MENU_PAGES].find((item) =>
    isWithin(pathname, item),
  )?.label;
