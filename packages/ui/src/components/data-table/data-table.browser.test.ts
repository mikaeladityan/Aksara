import { expect, test, vi } from "vitest";
import { page } from "vitest/browser";
import { render } from "vitest-browser-svelte";
import Fixture from "./data-table.fixture.svelte";

const rows = [{ id: "1", name: "Bagas", sessions: 1 }];
const table = () => page.getByRole("table", { name: "Daftar akun" });
const header = (name: string) => page.getByRole("columnheader", { name });

test("a sortable header is a button that asks for its key", async () => {
  const onSort = vi.fn();
  await render(Fixture, { rows, onSort });
  await expect.element(header("Nama")).toHaveAttribute("aria-sort", "none");
  await page.getByRole("button", { name: "Nama" }).click();
  expect(onSort).toHaveBeenCalledWith("name");
  await expect.element(header("Sesi aktif")).not.toHaveAttribute("aria-sort");
  await expect.element(page.getByRole("button", { name: "Sesi aktif" })).not.toBeInTheDocument();
});

test.each([
  ["asc", "ascending"],
  ["desc", "descending"],
] as const)("aria-sort follows the %s sort", async (dir, expected) => {
  await render(Fixture, { rows, sort: { key: "name", dir } });
  await expect.element(header("Nama")).toHaveAttribute("aria-sort", expected);
});

test("rows show their cells and actions", async () => {
  await render(Fixture, { rows });
  await expect.element(page.getByRole("cell", { name: "Bagas", exact: true })).toBeVisible();
  await expect.element(page.getByRole("link", { name: "Detail Bagas" })).toBeVisible();
  await expect.element(table()).toHaveAttribute("aria-busy", "false");
});

test("the first load shows skeleton rows, not the empty state", async () => {
  await render(Fixture, {});
  await expect.element(table()).toHaveAttribute("aria-busy", "true");
  expect(document.querySelectorAll("[data-slot=skeleton]").length).toBeGreaterThan(0);
  await expect.element(page.getByText("Belum ada akun.")).not.toBeInTheDocument();
});

test("a refresh keeps the rows and says it is busy", async () => {
  await render(Fixture, { rows, refreshing: true });
  await expect.element(page.getByRole("cell", { name: "Bagas", exact: true })).toBeVisible();
  await expect.element(table()).toHaveAttribute("aria-busy", "true");
  expect(document.querySelector("[data-slot=skeleton]")).toBeNull();
});

test("no row shows the empty state", async () => {
  await render(Fixture, { rows: [] });
  await expect.element(page.getByText("Belum ada akun.")).toBeVisible();
});

test("the scrolling box can take the focus and has a name", async () => {
  await render(Fixture, { rows });
  const box = page.getByRole("region", { name: "Daftar akun" });
  await expect.element(box).toHaveAttribute("tabindex", "0");
});
