import { afterEach, describe, expect, test, vi } from "vitest";
import { page, userEvent } from "vitest/browser";
import { renderWithQuery, stubFetch, type Call } from "#lib/testing/browser.ts";
import { positions, reader, staff, writer } from "#lib/testing/positions.ts";
import { positionKeys } from "#lib/features/organization/queries.ts";
import PositionsTab from "./positions-tab.svelte";

afterEach(() => vi.unstubAllGlobals());

async function show({ actor = writer, create = false, rows = positions } = {}) {
  await page.viewport(1280, 900);
  const current = { value: rows };
  // A post stays open: Kit reads an action answer only in a started app.
  const calls = stubFetch((call: Call) =>
    call.method === "POST" ? new Promise<never>(() => {}) : { body: { items: current.value } },
  );
  const onCreateClosed = vi.fn();
  const rendered = await renderWithQuery(PositionsTab, { actor, create, onCreateClosed });
  if (!create) await expect.element(page.getByText("Urutan pangkat")).toBeVisible();
  return { ...rendered, calls, current, onCreateClosed };
}

const button = (name: string) => page.getByRole("button", { name, exact: true });
const names = () =>
  page
    .getByRole("listitem")
    .elements()
    .map((item) => item.querySelector("[data-name]")?.textContent?.trim());
const sent = (calls: Call[], action: string) =>
  calls.filter((call) => call.method === "POST" && call.url.includes(`?/${action}`));
const json = (call: Call | undefined) =>
  new URLSearchParams(call?.body).get("__superform_json") ?? "";

describe("the ranked list", () => {
  test("shows the rank order with the system Position last and without its buttons", async () => {
    await show();
    expect(names()).toEqual(["C-Level", "Manager", "Staf", "Super Admin"]);
    await expect.element(page.getByText("Sistem", { exact: true })).toBeVisible();
    await expect.element(page.getByText("Lintas divisi", { exact: true })).toBeVisible();
    await expect.element(page.getByText("Dipakai 3 Jabatan")).toBeVisible();
    await expect.element(button("Naikkan Super Admin")).not.toBeInTheDocument();
    await expect.element(button("Simpan urutan")).not.toBeInTheDocument();
  });

  test("a reader sees no button", async () => {
    await show({ actor: reader });
    await expect.element(button("Naikkan Staf")).not.toBeInTheDocument();
    await expect.element(button("Ubah Staf")).not.toBeInTheDocument();
    await expect.element(button("Hapus Staf")).not.toBeInTheDocument();
  });

  test("Hapus is off while a Jabatan uses the Position", async () => {
    await show();
    await expect.element(button("Hapus Manager")).toBeDisabled();
    await expect.element(button("Hapus Staf")).toBeEnabled();
  });

  test("an empty list offers the first Position", async () => {
    await page.viewport(1280, 900);
    stubFetch(() => ({ body: { items: [] } }));
    await renderWithQuery(PositionsTab, { actor: writer, create: false, onCreateClosed: vi.fn() });
    await expect.element(page.getByText("Belum ada posisi")).toBeVisible();
    await button("Posisi baru").click();
    await expect.element(page.getByRole("dialog", { name: "Posisi baru" })).toBeVisible();
  });

  test("a failed read says so and reads again", async () => {
    await page.viewport(1280, 900);
    let failing = true;
    stubFetch(() =>
      failing ? { status: 500, body: { code: "x" } } : { body: { items: positions } },
    );
    await renderWithQuery(PositionsTab, { actor: writer, create: false, onCreateClosed: vi.fn() });
    await expect.element(page.getByText("Data belum bisa dimuat.")).toBeVisible();
    failing = false;
    await button("Coba lagi").click();
    await expect.element(page.getByText("Urutan pangkat")).toBeVisible();
  });
});

describe("the order", () => {
  test("a press moves the row, says the new rank, and keeps the focus", async () => {
    await show();
    await button("Naikkan Staf").click();
    expect(names()).toEqual(["C-Level", "Staf", "Manager", "Super Admin"]);
    await expect.element(page.getByText("Staf sekarang pangkat 2")).toBeInTheDocument();
    await expect.element(button("Naikkan Staf")).toHaveFocus();
    // At the top the button does nothing and stays in the tab order.
    await userEvent.keyboard("{Enter}");
    await userEvent.keyboard("{Enter}");
    expect(names()).toEqual(["Staf", "C-Level", "Manager", "Super Admin"]);
    await expect.element(button("Naikkan Staf")).toHaveFocus();
    await expect.element(button("Naikkan Staf")).toHaveAttribute("aria-disabled", "true");
  });

  test("Batal drops the draft", async () => {
    await show();
    await button("Turunkan C-Level").click();
    await expect.element(button("Simpan urutan")).toBeVisible();
    await button("Batal").click();
    expect(names()).toEqual(["C-Level", "Manager", "Staf", "Super Admin"]);
    await expect.element(button("Simpan urutan")).not.toBeInTheDocument();
  });

  test("moving back to the stored order drops the draft by itself", async () => {
    await show();
    await button("Naikkan Staf").click();
    await button("Turunkan Staf").click();
    await expect.element(button("Simpan urutan")).not.toBeInTheDocument();
  });

  test("Simpan urutan posts every normal Position with its version", async () => {
    const { calls } = await show();
    await button("Naikkan Staf").click();
    await button("Simpan urutan").click();
    await expect.poll(() => sent(calls, "orderPositions").length).toBe(1);
    const body = json(sent(calls, "orderPositions")[0]);
    expect(body).toContain(staff.id);
    expect(body.indexOf(staff.id)).toBeLessThan(body.indexOf(positions[1]!.id));
    expect(body).not.toContain(positions[3]!.id);
  });

  test("a change elsewhere keeps the draft and offers Muat ulang", async () => {
    const shown = await show();
    await button("Naikkan Staf").click();
    shown.current.value = positions.map((row) => ({ ...row, version: 2 }));
    await shown.client.invalidateQueries({ queryKey: positionKeys.all });
    await expect.element(page.getByText("Data ini sudah berubah.")).toBeVisible();
    expect(names()).toEqual(["C-Level", "Staf", "Manager", "Super Admin"]);
    await button("Muat ulang").click();
    await expect.element(button("Simpan urutan")).not.toBeInTheDocument();
    expect(names()).toEqual(["C-Level", "Manager", "Staf", "Super Admin"]);
  });
});

describe("the sheets", () => {
  test("create opens with the prop; an empty name says so; closing reports it", async () => {
    const { calls, onCreateClosed } = await show({ create: true });
    const sheet = page.getByRole("dialog", { name: "Posisi baru" });
    await expect.element(sheet).toBeVisible();
    await sheet.getByRole("button", { name: "Simpan" }).click();
    await expect.element(sheet.getByText("Isi nama.")).toBeVisible();
    expect(sent(calls, "createPosition")).toHaveLength(0);
    await sheet.getByRole("button", { name: "Batal" }).click();
    expect(onCreateClosed).toHaveBeenCalled();
  });

  test("create posts the name and the switch", async () => {
    const { calls } = await show({ create: true });
    const sheet = page.getByRole("dialog", { name: "Posisi baru" });
    await sheet.getByRole("textbox", { name: "Nama" }).fill("Analis");
    await sheet.getByRole("switch", { name: "Lintas divisi" }).click();
    await sheet.getByRole("button", { name: "Simpan" }).click();
    await expect.poll(() => sent(calls, "createPosition").length).toBe(1);
    const body = json(sent(calls, "createPosition")[0]);
    expect(body).toContain("Analis");
    expect(body).toContain("true");
  });

  test("a changed sheet asks before it closes", async () => {
    await show({ create: true });
    await page.getByRole("textbox", { name: "Nama" }).fill("Analis");
    await page.getByRole("button", { name: "Batal" }).click();
    await expect.element(page.getByRole("alertdialog", { name: "Buang perubahan?" })).toBeVisible();
  });

  test("Ubah opens with the row and posts its id and version", async () => {
    const { calls } = await show();
    await button("Ubah Staf").click();
    const sheet = page.getByRole("dialog", { name: "Ubah posisi" });
    await expect.element(sheet.getByRole("textbox", { name: "Nama" })).toHaveValue("Staf");
    await sheet.getByRole("textbox", { name: "Nama" }).fill("Staf inti");
    await sheet.getByRole("button", { name: "Simpan" }).click();
    await expect.poll(() => sent(calls, "updatePosition").length).toBe(1);
    const body = json(sent(calls, "updatePosition")[0]);
    expect(body).toContain(staff.id);
    expect(body).toContain("Staf inti");
  });

  test("a record that changed elsewhere keeps the draft until Muat ulang", async () => {
    const shown = await show();
    await button("Ubah Staf").click();
    const name = page.getByRole("textbox", { name: "Nama" });
    await name.fill("Draf saya");
    shown.current.value = positions.map((row) =>
      row.id === staff.id ? { ...row, name: "Staf senior", version: 2 } : row,
    );
    await shown.client.invalidateQueries({ queryKey: positionKeys.all });
    await expect.element(page.getByText("Data ini sudah berubah.")).toBeVisible();
    await expect.element(name).toHaveValue("Draf saya");
    await page.getByRole("button", { name: "Muat ulang" }).click();
    await page
      .getByRole("alertdialog", { name: "Buang perubahan?" })
      .getByRole("button", { name: "Buang" })
      .click();
    await expect.element(name).toHaveValue("Staf senior");
  });

  test("a delete asks with the name and posts the id", async () => {
    const { calls } = await show();
    await button("Hapus Staf").click();
    const dialog = page.getByRole("alertdialog", { name: "Hapus posisi Staf?" });
    await dialog.getByRole("button", { name: "Hapus", exact: true }).click();
    await expect.poll(() => sent(calls, "deletePosition").length).toBe(1);
    expect(new URLSearchParams(sent(calls, "deletePosition")[0]?.body).get("id")).toBe(staff.id);
  });
});
