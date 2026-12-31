import { superValidate } from "sveltekit-superforms";
import { zod4 } from "sveltekit-superforms/adapters";
import { expect, test } from "vitest";
import { page } from "vitest/browser";
import { render } from "vitest-browser-svelte";
import { registerForm } from "#lib/features/auth/schema.ts";
import Page from "./+page.svelte";

test("the answer keeps the typed email on the card and offers no second send", async () => {
  const form = await superValidate(
    { name: "Budi", email: "budi@example.test" },
    zod4(registerForm),
  );
  form.message = { type: "success", text: "Cek email Anda." };
  await render(Page, { data: { form } } as never); // reason: the page reads only the form

  await expect.element(page.getByText("budi@example.test")).toBeVisible();
  await expect.element(page.getByRole("status")).toHaveTextContent("Cek email Anda.");
  await expect.element(page.getByRole("button", { name: "Daftar" })).not.toBeInTheDocument();
});

// A native rule would show the browser's bubble first, and superforms then skips its check.
test("the form leaves the check to our schema", async () => {
  const form = await superValidate(zod4(registerForm));
  await render(Page, { data: { form } } as never); // reason: the page reads only the form

  await expect
    .element(page.getByRole("textbox", { name: "Email" }))
    .toHaveAttribute("type", "text");
  expect(document.querySelector("form")?.noValidate).toBe(false);
});

const confirm = { tone: "info", text: "Konfirmasi email ini dulu." } as const;

test("shows the notice above the form (AC27)", async () => {
  const form = await superValidate(zod4(registerForm));
  await render(Page, { data: { form, notice: confirm } } as never); // reason: the page reads form and notice

  await expect.element(page.getByText(confirm.text)).toBeVisible();
});

test("the notice leaves once the registration is sent", async () => {
  const form = await superValidate(
    { name: "Budi", email: "budi@example.test" },
    zod4(registerForm),
  );
  form.message = { type: "success", text: "Cek email Anda." };
  await render(Page, { data: { form, notice: confirm } } as never); // reason: the page reads form and notice

  await expect.element(page.getByText(confirm.text)).not.toBeInTheDocument();
});
