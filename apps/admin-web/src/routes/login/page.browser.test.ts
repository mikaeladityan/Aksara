import { superValidate } from "sveltekit-superforms";
import { zod4 } from "sveltekit-superforms/adapters";
import { afterEach, expect, test, vi } from "vitest";
import { page } from "vitest/browser";
import { render } from "vitest-browser-svelte";
import { loginForm } from "#lib/features/auth/schema.ts";
import Page from "./+page.svelte";

afterEach(() => vi.unstubAllGlobals());

test("a second submit while the first runs is one call", async () => {
  const fetch = vi.fn(() => new Promise<Response>(() => {}));
  vi.stubGlobal("fetch", fetch);
  const form = await superValidate(zod4(loginForm));
  await render(Page, { data: { form, notice: null } } as never); // reason: the page reads only these two

  await page.getByRole("textbox", { name: "Email" }).fill("budi@example.test");
  await page.getByPlaceholder("Masukkan password").fill("a password of budi");
  const button = page.getByRole("button", { name: "Masuk" });
  await button.click();
  await expect.element(button).toBeDisabled();
  document.querySelector("form")?.requestSubmit();

  await expect.poll(() => fetch.mock.calls.length).toBe(1);
});

test("the card shows the heading and its line, and no required mark", async () => {
  const form = await superValidate(zod4(loginForm));
  await render(Page, { data: { form, notice: null } } as never); // reason: the page reads only these two

  await expect
    .element(page.getByRole("heading", { level: 1, name: "Masuk ke Aksara Admin" }))
    .toBeVisible();
  await expect.element(page.getByText("Khusus tim internal Aksara.")).toBeVisible();
  await expect.element(page.getByText("*")).not.toBeInTheDocument();
});

// Superforms skips its own check on a `novalidate` form, and a native rule would show the browser's bubble
// first. A submit needs a started app, so the run of the check itself belongs to the UAT run.
test("the form leaves the check to our schema", async () => {
  const form = await superValidate(zod4(loginForm));
  await render(Page, { data: { form, notice: null } } as never); // reason: the page reads only these two

  await expect
    .element(page.getByRole("textbox", { name: "Email" }))
    .toHaveAttribute("type", "text");
  expect(document.querySelector("form")?.noValidate).toBe(false);
});
