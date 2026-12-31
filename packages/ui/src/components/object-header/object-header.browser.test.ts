import { expect, test } from "vitest";
import { page } from "vitest/browser";
import { render } from "vitest-browser-svelte";
import "#ui/styles.css";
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

const long = "N".repeat(100); // one word: nothing to break at
const fits = (element: Element) => element.scrollWidth <= element.clientWidth;

test("a long title wraps inside the header and stays clear of the actions", async () => {
  await page.viewport(1280, 800);
  await render(Fixture, { title: long });
  const header = document.querySelector("header")!;
  expect(fits(header)).toBe(true);
  const title = document.querySelector("h1")!.getBoundingClientRect();
  const action = page.getByRole("link", { name: "Nonaktifkan" }).element().getBoundingClientRect();
  expect(title.right <= action.left || title.bottom <= action.top).toBe(true);
  expect(action.right).toBeLessThanOrEqual(header.getBoundingClientRect().right);
});
