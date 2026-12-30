import { expect, test } from "vitest";
import { page } from "vitest/browser";
import { render } from "vitest-browser-svelte";
import Fixture from "./empty-state.fixture.svelte";

test("names the object, explains, and shows the action only when given", async () => {
  const plain = await render(Fixture);
  await expect.element(page.getByRole("heading", { name: "Belum ada akun" })).toBeVisible();
  await expect.element(page.getByText("Buat akun pertama untuk tim Anda.")).toBeVisible();
  await expect.element(page.getByRole("link")).not.toBeInTheDocument();
  await plain.unmount();

  await render(Fixture, { withAction: true });
  await expect.element(page.getByRole("link", { name: "Akun baru" })).toBeVisible();
});
