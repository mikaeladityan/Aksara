import { expect, test } from "vitest";
import { page } from "vitest/browser";
import { render } from "vitest-browser-svelte";
import Fixture from "./object-header.fixture.svelte";

test("shows the way back, one h1, the status, and the actions", async () => {
  await render(Fixture);
  await expect
    .element(page.getByRole("link", { name: "Organisasi" }))
    .toHaveAttribute("href", "/organization");
  await expect
    .element(page.getByRole("heading", { level: 1, name: "Staf Dukungan" }))
    .toBeVisible();
  await expect.element(page.getByText("Aktif")).toBeVisible();
  await expect.element(page.getByText("Divisi Operasional")).toBeVisible();
  await expect.element(page.getByRole("link", { name: "Nonaktifkan" })).toBeVisible();
});
