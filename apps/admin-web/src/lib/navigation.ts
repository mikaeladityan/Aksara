import { can, type Grants, type Operation } from "@aksara/api-client";
import HouseIcon from "@lucide/svelte/icons/house";
import NetworkIcon from "@lucide/svelte/icons/network";
import UsersIcon from "@lucide/svelte/icons/users";
import type { Component } from "svelte";

export type NavItem = {
  label: string;
  href: string;
  icon: Component;
  /** The call that fills the page. Without one, every signed-in person sees the item. */
  operation?: Operation;
  /** The line of the shortcut card on the home page. */
  help?: string;
};
export type NavGroup = { label?: string; items: NavItem[] };

/** Only pages that exist. */
export const NAVIGATION: NavGroup[] = [
  { items: [{ label: "Beranda", href: "/", icon: HouseIcon }] },
  {
    label: "Platform",
    items: [
      {
        label: "Akun admin",
        href: "/accounts",
        icon: UsersIcon,
        operation: "GET /admin/accounts",
        help: "Akun tim internal dan jabatannya",
      },
      {
        label: "Organisasi",
        href: "/organization",
        icon: NetworkIcon,
        operation: "GET /admin/organization",
        help: "Divisi, Jabatan, dan izinnya",
      },
    ],
  },
];

export const visibleNavigation = (actor: Grants, navigation = NAVIGATION): NavGroup[] =>
  navigation
    .map((group) => ({
      ...group,
      items: group.items.filter((item) => !item.operation || can(actor, item.operation)),
    }))
    .filter((group) => group.items.length > 0);

/** Own-account pages sit in the account menu, not in the navigation (DS-L06). */
const OWN_ACCOUNT: Pick<NavItem, "label" | "href" | "help"> = {
  label: "Akun saya",
  href: "/account",
  help: "Password, kode pemulihan, dan sesi aktif",
};

/** True for the page of an item and for its sub-pages. The home page has no sub-pages. */
export const isWithin = (pathname: string, { href }: Pick<NavItem, "href">) =>
  pathname === href || (href !== "/" && pathname.startsWith(`${href}/`));

export const pageLabel = (pathname: string) =>
  [...NAVIGATION.flatMap((group) => group.items), OWN_ACCOUNT].find((item) =>
    isWithin(pathname, item),
  )?.label;

/** The cards of the home page: the own account, then each area that the person can open. */
export const shortcuts = (actor: Grants) => [
  OWN_ACCOUNT,
  ...visibleNavigation(actor)
    .flatMap((group) => group.items)
    .filter((item) => item.href !== "/"),
];
