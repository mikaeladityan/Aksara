import { expect, test, vi } from "vitest";
import { page, userEvent } from "vitest/browser";
import { render } from "vitest-browser-svelte";
import SearchInput from "./search-input.svelte";

async function setup() {
  const onSearch = vi.fn<(text: string | undefined) => void>();
  await render(SearchInput, { label: "Cari nama atau email", onSearch });
  const box = page.getByRole("searchbox", { name: "Cari nama atau email" });
  return { onSearch, box };
}

test("searches once, with the trimmed text, after the typing stops", async () => {
  const { onSearch, box } = await setup();
  await box.fill(" budi ");
  expect(onSearch).not.toHaveBeenCalled();
  await expect.poll(() => onSearch.mock.calls).toEqual([["budi"]]);
});

test("Enter searches at once", async () => {
  const { onSearch, box } = await setup();
  await box.fill("budi");
  await userEvent.keyboard("{Enter}");
  expect(onSearch.mock.calls).toEqual([["budi"]]);
});

test("a short text sends nothing and says why", async () => {
  const { onSearch, box } = await setup();
  await box.fill("ab");
  await userEvent.keyboard("{Enter}");
  await expect.element(box).toHaveAccessibleDescription("Ketik minimal 3 huruf atau angka");
  expect(onSearch).not.toHaveBeenCalled();
});

test("a long text sends nothing and says why", async () => {
  const { onSearch, box } = await setup();
  await box.fill("a".repeat(101));
  await userEvent.keyboard("{Enter}");
  await expect.element(box).toHaveAccessibleDescription("Maksimal 100 karakter");
  expect(onSearch).not.toHaveBeenCalled();
});

test("the clear button empties the box, searches for nothing, and keeps the focus", async () => {
  const { onSearch, box } = await setup();
  await box.fill("budi");
  await userEvent.keyboard("{Enter}");
  await page.getByRole("button", { name: "Hapus pencarian" }).click();
  await expect.element(box).toHaveValue("");
  await expect.element(box).toHaveFocus();
  expect(onSearch.mock.calls).toEqual([["budi"], [undefined]]);
  await expect
    .element(page.getByRole("button", { name: "Hapus pencarian" }))
    .not.toBeInTheDocument();
});
