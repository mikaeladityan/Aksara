import { expect, test, vi } from "vitest";
import { page } from "vitest/browser";
import { render } from "vitest-browser-svelte";
import Fixture from "./password-input.fixture.svelte";

test("the button shows and hides the text, keeps it, and does not submit", async () => {
  const onSubmitted = vi.fn();
  await render(Fixture, { onSubmitted });
  const input = page.getByLabelText("Password", { exact: true });
  await input.fill("rahasia sekali");
  await expect.element(input).toHaveAttribute("type", "password");

  await page.getByRole("button", { name: "Tampilkan password" }).click();
  await expect.element(input).toHaveAttribute("type", "text");
  await expect.element(input).toHaveValue("rahasia sekali");

  const hide = page.getByRole("button", { name: "Sembunyikan password" });
  await expect.element(hide).not.toHaveAttribute("aria-pressed");
  await hide.click();
  await expect.element(input).toHaveAttribute("type", "password");
  await expect.element(input).toHaveValue("rahasia sekali");
  expect(onSubmitted).not.toHaveBeenCalled();
});
