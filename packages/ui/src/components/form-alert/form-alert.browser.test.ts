import { expect, test } from "vitest";
import { page } from "vitest/browser";
import { render } from "vitest-browser-svelte";
import FormAlert from "./form-alert.svelte";

test("an error message takes the focus, also when it arrives later", async () => {
  const screen = await render(FormAlert, { message: undefined });
  await expect.element(page.getByRole("alert")).not.toBeInTheDocument();

  await screen.rerender({ message: "Email atau password salah." });
  const alert = page.getByRole("alert");
  await expect.element(alert).toHaveTextContent("Email atau password salah.");
  await expect.element(alert).toHaveFocus();
});

test.each(["info", "success"] as const)("a %s message is a status without focus", async (tone) => {
  await render(FormAlert, { message: "Tersimpan.", tone });
  const status = page.getByRole("status");
  await expect.element(status).toHaveTextContent("Tersimpan.");
  await expect.element(status).not.toHaveFocus();
});
