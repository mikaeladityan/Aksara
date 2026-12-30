import { superValidate } from "sveltekit-superforms";
import { zod4 } from "sveltekit-superforms/adapters";
import { afterEach, expect, test, vi } from "vitest";
import { page } from "vitest/browser";
import { render } from "vitest-browser-svelte";
import RecoveryCodes from "#lib/features/auth/components/recovery-codes.svelte";
import { codeForm, passwordForm } from "#lib/features/auth/schema.ts";
import Page from "./+page.svelte";

afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

const posted = { qr: { size: 29, path: "M4 4h1v1h-1z" }, secret: "JBSWY3DPEHPK3PXP" };
const qr = () => page.getByRole("img", { name: "Kode QR untuk aplikasi autentikator" });
const secret = () => page.getByText("JBSW Y3DP EHPK 3PXP");

async function renderStep(state: object = {}) {
  const form = { ...(await superValidate(zod4(codeForm))), ...state };
  const data = { step: "mfa", email: "budi@example.test", target: "/", form };
  await render(Page, { data, form: posted } as never); // reason: the page reads only these two
  await page.getByText("Tidak bisa memindai? Tampilkan kunci").click();
}

// Kit applies an action answer only in a started app, so the round trip itself belongs to the UAT run.
test("the QR code and the secret stay while the code is checked", async () => {
  const fetch = vi.fn(() => new Promise<Response>(() => {}));
  vi.stubGlobal("fetch", fetch);
  await renderStep();

  await page.getByRole("textbox", { name: "Kode 6 digit" }).fill("000000");
  await page.getByRole("button", { name: "Aktifkan" }).click();
  await expect.poll(() => fetch.mock.calls.length).toBe(1);

  await expect.element(qr()).toBeVisible();
  await expect.element(secret()).toBeVisible();
});

test("a wrong code shows its text beside the QR code and the secret", async () => {
  await renderStep({ errors: { code: ["Kode salah atau sudah dipakai."] } });

  await expect.element(page.getByText("Kode salah atau sudah dipakai.")).toBeVisible();
  await expect.element(qr()).toBeVisible();
  await expect.element(secret()).toBeVisible();
});

test("a lost enrollment hides the old QR code and offers a new one", async () => {
  const form = await superValidate(zod4(codeForm));
  const message = { type: "error", text: "Kode QR sudah tidak berlaku.", code: "mfa_not_started" };
  const data = { step: "mfa", email: "budi@example.test", target: "/", form: { ...form, message } };
  await render(Page, { data, form: posted } as never); // reason: the page reads only these two

  await expect.element(page.getByText("Kode QR sudah tidak berlaku.")).toBeVisible();
  await expect.element(page.getByRole("button", { name: "Tampilkan kode QR" })).toBeVisible();
  await expect.element(qr()).not.toBeInTheDocument();
});

test("the codes need the check mark, and a refused copy says so", async () => {
  const codes = Array.from({ length: 10 }, (_, index) => `code-${index}`);
  const onContinue = vi.fn();
  vi.spyOn(navigator.clipboard, "writeText").mockRejectedValue(new Error("denied"));
  await render(RecoveryCodes, { codes, continueLabel: "Lanjut ke Aksara Admin", onContinue });
  await expect.element(page.getByText("code-9")).toBeVisible();

  await page.getByRole("button", { name: "Salin" }).click();
  await expect
    .element(page.getByText("Browser menolak menyalin. Unduh atau catat kodenya."))
    .toBeVisible();

  const proceed = page.getByRole("button", { name: "Lanjut ke Aksara Admin" });
  const check = page.getByRole("checkbox", { name: "Saya sudah menyimpan kode ini" });
  await expect.element(proceed).toBeEnabled();
  await proceed.click();
  await expect.element(page.getByText("Centang dulu setelah kode tersimpan.")).toBeVisible();
  await expect.element(check).toHaveFocus();
  expect(onContinue).not.toHaveBeenCalled();

  await check.click();
  await proceed.click();
  expect(onContinue).toHaveBeenCalledOnce();
});

test.each([
  ["password", passwordForm],
  ["mfa", codeForm],
])("the forms of the %s step leave the check to our schema", async (step, schema) => {
  const form = await superValidate(zod4(schema as typeof codeForm));
  const data = { step, email: "budi@example.test", target: "/", form };
  await render(Page, { data, form: posted } as never); // reason: the page reads only these two

  const forms = [...document.querySelectorAll("form")];
  expect(forms.length).toBeGreaterThan(1);
  expect(forms.filter((item) => item.noValidate)).toEqual([]);
});
