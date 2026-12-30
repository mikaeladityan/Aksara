import { expect, test, vi } from "vitest";
import { page } from "vitest/browser";
import { render } from "vitest-browser-svelte";
import Fixture from "./submit-button.fixture.svelte";

test("a second click while the form is sent does nothing", async () => {
  const onSubmitted = vi.fn();
  await render(Fixture, { onSubmitted });
  const button = page.getByRole("button", { name: "Masuk" });
  await button.click();
  await expect.element(button).toBeDisabled();
  await expect.element(button).toHaveAttribute("aria-busy", "true");
  await button.click({ force: true });
  expect(onSubmitted).toHaveBeenCalledTimes(1);
});
