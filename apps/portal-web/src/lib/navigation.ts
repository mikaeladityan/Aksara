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

export const pageLabel = (pathname: string) =>
  NAVIGATION.flatMap((group) => group.items).find((item) => isWithin(pathname, item))?.label;
