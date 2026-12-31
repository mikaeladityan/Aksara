import { superValidate } from "sveltekit-superforms";
import { zod4 } from "sveltekit-superforms/adapters";
import { expect, test } from "vitest";
import { page } from "vitest/browser";
import { render } from "vitest-browser-svelte";
import { forgotForm } from "#lib/features/auth/schema.ts";
import Page from "./+page.svelte";

test("Kirim ulang opens the form again with the typed email, and no URL holds it (X6)", async () => {
  const form = await superValidate({ email: "budi@example.test" }, zod4(forgotForm));
  form.message = { type: "success", text: "Cek email Anda." };
  await render(Page, { data: { form } } as never); // reason: the page reads only the form
  const address = location.href;

  await page.getByRole("button", { name: "Kirim ulang" }).click();

  await expect
    .element(page.getByRole("textbox", { name: "Email" }))
    .toHaveValue("budi@example.test");
  await expect.element(page.getByRole("button", { name: "Kirim tautan" })).toBeVisible();
  expect(location.href).toBe(address);
});
