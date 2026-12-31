import { superValidate } from "sveltekit-superforms";
import { zod4 } from "sveltekit-superforms/adapters";
import { expect, test } from "vitest";
import { page } from "vitest/browser";
import { render } from "vitest-browser-svelte";
import { resetForm } from "#lib/features/auth/schema.ts";
import Page from "./+page.svelte";

test("a dead link shows no form and leads to a new request (AC10)", async () => {
  const form = await superValidate(zod4(resetForm), { errors: false });
  await render(Page, { data: { form, dead: true } } as never); // reason: the page reads only these two

  await expect
    .element(page.getByRole("status"))
    .toHaveTextContent("Tautan ini sudah tidak berlaku.");
  await expect
    .element(page.getByRole("link", { name: "Minta tautan baru" }))
    .toHaveAttribute("href", "/forgot-password");
  await expect
    .element(page.getByRole("button", { name: "Simpan password" }))
    .not.toBeInTheDocument();
});
