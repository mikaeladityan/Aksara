import { superValidate } from "sveltekit-superforms";
import { zod4 } from "sveltekit-superforms/adapters";
import { afterEach, expect, test, vi } from "vitest";
import { page } from "vitest/browser";
import { renderWithQuery, stubFetch, type Call } from "#lib/testing/browser.ts";
import { createAccountForm } from "#lib/features/accounts/schema.ts";
import AccountCreateSheet from "./account-create-sheet.svelte";

afterEach(() => vi.unstubAllGlobals());

const position = { id: "0197b1c2-0000-7000-8000-000000000002", label: "Staf", hint: "Ops" };

async function open() {
  await page.viewport(1280, 900);
  const data = await superValidate(zod4(createAccountForm), { id: "create" });
  const props = {
    data,
    open: true,
    onClose: vi.fn(),
    onClosed: vi.fn(),
    onCreated: vi.fn(),
  };
  const rendered = await renderWithQuery(AccountCreateSheet, props);
  await expect.element(page.getByRole("dialog", { name: "Akun baru" })).toBeVisible();
  return { ...rendered, props };
}

const password = () => page.getByLabelText("Password sementara", { exact: false }).first();
const save = () => page.getByRole("button", { name: "Tambah akun" });

async function fill() {
  await page.getByRole("textbox", { name: "Nama" }).fill("Hana Lestari");
  await page.getByRole("textbox", { name: "Email" }).fill("hana@example.test");
  await page.getByRole("combobox", { name: "Jabatan" }).click();
  await page.getByRole("option", { name: "Staf", exact: false }).click();
  await page.getByRole("button", { name: "Buat acak" }).click();
}

// Kit reads an action answer only in a started app, so the answers belong to the browser run.
const stub = () =>
  stubFetch((call) =>
    call.method === "POST" ? new Promise<never>(() => {}) : { body: { items: [position] } },
  );
const posts = (calls: Call[]) => calls.filter((call) => call.method === "POST");

test("Buat acak fills the field and shows the text", async () => {
  stub();
  await open();
  await page.getByRole("button", { name: "Buat acak" }).click();
  const value = (password().element() as HTMLInputElement).value;
  expect(value).toMatch(/^.{4}-.{4}-.{4}-.{4}$/);
  await expect.element(page.getByText(value)).toBeVisible();
});

test("an empty form says what is missing and posts nothing", async () => {
  const calls = stub();
  await open();
  await save().click();
  await expect.element(page.getByText("Isi nama.")).toBeVisible();
  await expect.element(page.getByText("Pilih Jabatan.")).toBeVisible();
  expect(calls.filter((call) => call.method === "POST")).toHaveLength(0);
});

test("a save posts the typed fields once, with the password", async () => {
  const calls = stub();
  await open();
  await fill();
  const value = (password().element() as HTMLInputElement).value;
  await save().click();
  await expect.poll(() => posts(calls).length).toBe(1);
  await expect.element(save()).toBeDisabled();
  const sent = new URLSearchParams(posts(calls)[0]?.body);
  expect(Object.fromEntries(sent)).toMatchObject({
    name: "Hana Lestari",
    email: "hana@example.test",
    role_id: position.id,
    password: value,
  });
});

test("a changed form asks before it closes", async () => {
  stub();
  const { props } = await open();
  await page.getByRole("textbox", { name: "Nama" }).fill("Hana");
  await page.getByRole("button", { name: "Batal" }).click();
  await expect.element(page.getByRole("alertdialog", { name: "Buang perubahan?" })).toBeVisible();
  expect(props.onClose).not.toHaveBeenCalled();
});
