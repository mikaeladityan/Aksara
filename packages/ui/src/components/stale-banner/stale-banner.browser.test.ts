import { expect, test, vi } from "vitest";
import { page } from "vitest/browser";
import { render } from "vitest-browser-svelte";
import StaleBanner from "./stale-banner.svelte";

test("a changed record is announced politely and offers a reload", async () => {
  const onReload = vi.fn();
  await render(StaleBanner, { onReload });
  await expect
    .element(page.getByRole("status"))
    .toHaveTextContent("Data ini sudah berubah. Muat ulang");
  await page.getByRole("button", { name: "Muat ulang" }).click();
  expect(onReload).toHaveBeenCalledOnce();
  expect(document.activeElement).not.toBe(document.querySelector("[role=status]"));
});

test("a removed record says so and has no button", async () => {
  await render(StaleBanner, { gone: true, onReload: vi.fn() });
  await expect.element(page.getByRole("status")).toHaveTextContent("Data ini sudah dihapus.");
  await expect.element(page.getByRole("button")).not.toBeInTheDocument();
});
