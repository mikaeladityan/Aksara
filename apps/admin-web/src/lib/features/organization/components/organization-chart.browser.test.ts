import { afterEach, expect, test, vi } from "vitest";
import { page } from "vitest/browser";
import { renderWithQuery } from "#lib/testing/browser.ts";
import "@aksara/ui/styles.css";
import OrganizationChart from "./organization-chart.svelte";
import { divisions, ids } from "./fixtures.ts";

afterEach(() => vi.unstubAllGlobals());

async function chart(props: Record<string, unknown> = {}) {
  await page.viewport(1280, 900);
  const handlers = {
    onRetry: vi.fn(),
    onCreate: vi.fn(),
    onDivision: vi.fn(),
    onRole: vi.fn(),
  };
  await renderWithQuery(OrganizationChart, {
    divisions,
    failed: false,
    canWrite: true,
    ...handlers,
    ...props,
  });
  return handlers;
}

const box = (name: string) => page.getByRole("button", { name, exact: true });
const search = () => page.getByRole("searchbox");

test("a box and a Jabatan open their sheet, and a hidden Divisi is not in the chart", async () => {
  const { onDivision, onRole } = await chart();
  await box("Operasional").click();
  expect(onDivision).toHaveBeenCalledWith(ids.ops);
  await page.getByRole("button", { name: /^Manager/ }).click();
  expect(onRole).toHaveBeenCalledWith(ids.role);
  await expect.element(box("Lama")).not.toBeInTheDocument();
});

test("a search keeps the parents of a match and says when nothing matches", async () => {
  await chart();
  await search().fill("oper");
  await expect.element(box("Operasional")).toBeVisible();
  await expect.element(box("Direksi")).toBeVisible();
  await expect.element(box("Gudang")).not.toBeInTheDocument();
  await search().fill("zzz");
  await expect
    .element(page.getByText("Tidak ada divisi, jabatan, atau akun yang cocok."))
    .toBeVisible();
});

test("an Account search asks from 3 letters and keeps the Jabatan of the answer", async () => {
  const findAccounts = vi.fn(async () => [ids.role]);
  await chart({ findAccounts });
  await search().fill("sa");
  await search().fill("sari");
  await expect.element(box("Operasional")).toBeVisible();
  await expect.poll(() => findAccounts.mock.calls).toEqual([["sari"]]);
});

test("fold, fold all, and zoom change the chart", async () => {
  await chart();
  await box("Lipat Direksi").click();
  await expect.element(box("Operasional")).not.toBeInTheDocument();
  await box("Buka semua").click();
  await expect.element(box("Operasional")).toBeVisible();
  await box("Perkecil").click();
  await expect.element(page.getByText("90%")).toBeVisible();
  await expect.element(box("Perbesar")).toBeEnabled();
});

test("an empty chart offers the first Divisi, a failed one a retry", async () => {
  const { onCreate } = await chart({ divisions: [] });
  await box("Divisi puncak").click();
  expect(onCreate).toHaveBeenCalled();
});

test("a failed chart says so", async () => {
  const { onRetry } = await chart({ divisions: undefined, failed: true });
  await expect.element(page.getByText("Bagan belum bisa dimuat.")).toBeVisible();
  await box("Coba lagi").click();
  expect(onRetry).toHaveBeenCalled();
});

test("a wide chart opens with the top Divisi in view", async () => {
  const wide = [
    ...divisions,
    ...Array.from({ length: 12 }, (_, index) => ({
      ...divisions[2]!,
      id: `0197b1c2-0000-7000-8000-0000000001${String(index).padStart(2, "0")}`,
      name: `Unit ${index}`,
    })),
  ];
  await chart({ divisions: wide });
  const area = page.getByRole("region", { name: "Bagan organisasi" }).element();
  expect(area.scrollWidth).toBeGreaterThan(area.clientWidth);
  const outer = area.getBoundingClientRect();
  const top = box("Direksi").element().getBoundingClientRect();
  expect(top.left).toBeGreaterThan(outer.left);
  expect(top.right).toBeLessThan(outer.right);
});

test("a very long name stays inside its box", async () => {
  const name = `Unit ${"TanpaSpasi".repeat(9)}`;
  await chart({ divisions: [{ ...divisions[0]!, name }] });
  const button = box(name).element();
  const frame = button.closest(".org-box")!.getBoundingClientRect();
  expect(button.getBoundingClientRect().right).toBeLessThanOrEqual(frame.right);
  expect(button.scrollWidth).toBeLessThanOrEqual(button.clientWidth);
});

test("a Jabatan that matches has a visible outline", async () => {
  await chart();
  await search().fill("manag");
  const match = page.getByRole("button", { name: /^Manager/ }).element();
  await expect.poll(() => getComputedStyle(match).outlineStyle).toBe("solid");
});

test("a search that hides every sub-Divisi draws no empty level", async () => {
  await chart();
  await search().fill("direksi");
  await expect.element(box("Operasional")).not.toBeInTheDocument();
  const region = page.getByRole("region", { name: "Bagan organisasi" }).element();
  expect(region.querySelectorAll("ul.org-tree")).toHaveLength(1);
});

test("the top Divisi stays in view after a zoom", async () => {
  const wide = [
    ...divisions,
    ...Array.from({ length: 30 }, (_, index) => ({
      ...divisions[2]!,
      id: `0197b1c2-0000-7000-8000-0000000002${String(index).padStart(2, "0")}`,
      name: `Unit ${index}`,
    })),
  ];
  await chart({ divisions: wide });
  const area = page.getByRole("region", { name: "Bagan organisasi" }).element();
  for (let press = 0; press < 3; press++) await box("Perkecil").click();
  const outer = area.getBoundingClientRect();
  const top = box("Direksi").element().getBoundingClientRect();
  expect(top.left).toBeGreaterThan(outer.left);
  expect(top.right).toBeLessThan(outer.right);
});
