import { expect, test, vi } from "vitest";
import { page } from "vitest/browser";
import { render } from "vitest-browser-svelte";
import Pager from "./pager.svelte";

const previous = () => page.getByRole("button", { name: "Sebelumnya" });
const next = () => page.getByRole("button", { name: "Berikutnya" });
const first = () => page.getByRole("button", { name: "Halaman pertama" });

test("the only page has both buttons disabled", async () => {
  await render(Pager, { count: "6 akun di halaman ini" });
  await expect.element(page.getByText("6 akun di halaman ini")).toBeVisible();
  await expect.element(previous()).toBeDisabled();
  await expect.element(next()).toBeDisabled();
});

test("previous wins over first, and both directions call back", async () => {
  const onNext = vi.fn();
  const onPrevious = vi.fn();
  const onFirst = vi.fn();
  await render(Pager, { count: "20 akun", onNext, onPrevious, onFirst });
  await expect.element(first()).not.toBeInTheDocument();
  await previous().click();
  await next().click();
  expect(onPrevious).toHaveBeenCalledOnce();
  expect(onNext).toHaveBeenCalledOnce();
  expect(onFirst).not.toHaveBeenCalled();
});

test("a page without history offers the first page", async () => {
  const onFirst = vi.fn();
  await render(Pager, { count: "20 akun", onFirst });
  await expect.element(previous()).not.toBeInTheDocument();
  await first().click();
  expect(onFirst).toHaveBeenCalledOnce();
});
