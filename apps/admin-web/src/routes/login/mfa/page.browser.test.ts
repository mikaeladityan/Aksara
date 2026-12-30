import { superValidate } from "sveltekit-superforms";
import { zod4 } from "sveltekit-superforms/adapters";
import { expect, test } from "vitest";
import { page } from "vitest/browser";
import { render } from "vitest-browser-svelte";
import { codeForm } from "#lib/features/auth/schema.ts";
import Page from "./+page.svelte";

test("the recovery mode renames the field, empties it, and takes the focus", async () => {
  const form = await superValidate(zod4(codeForm));
  await render(Page, { data: { form, back: "/login" } } as never); // reason: the page reads only these two

  await expect
    .element(page.getByRole("heading", { level: 1, name: "Verifikasi dua langkah" }))
    .toBeVisible();
  const appLine = page.getByText("Buka aplikasi autentikator, lalu ketik kode 6 digit.");
  const recoveryLine = page.getByText("Ketik salah satu kode pemulihan Anda.");
  await expect.element(appLine).toBeVisible();
  await expect.element(page.getByText("*")).not.toBeInTheDocument();
  const app = page.getByRole("textbox", { name: "Kode 6 digit" });
  await expect.element(app).toHaveAttribute("inputmode", "numeric");
  await expect.element(app).toHaveAttribute("autocomplete", "one-time-code");
  await app.fill("12");
  await page.getByRole("button", { name: "Pakai kode pemulihan" }).click();

  const recovery = page.getByRole("textbox", { name: "Kode pemulihan" });
  await expect.element(recovery).toHaveAttribute("inputmode", "text");
  await expect.element(recovery).toHaveValue("");
  await expect.element(recovery).toHaveFocus();
  await expect.element(recoveryLine).toBeVisible();
  await expect.element(appLine).not.toBeInTheDocument();

  await page.getByRole("button", { name: "Pakai kode aplikasi" }).click();
  await expect.element(page.getByRole("textbox", { name: "Kode 6 digit" })).toHaveFocus();
});

test("the form leaves the check to our schema", async () => {
  const form = await superValidate(zod4(codeForm));
  await render(Page, { data: { form, back: "/login" } } as never); // reason: the page reads only these two
  expect(document.querySelector("form")?.noValidate).toBe(false);
});
