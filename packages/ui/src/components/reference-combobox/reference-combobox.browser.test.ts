import { expect, test, vi } from "vitest";
import { page, userEvent } from "vitest/browser";
import { render } from "vitest-browser-svelte";
import ReferenceCombobox, { type Option } from "./reference-combobox.svelte";

const staff: Option = { id: "1", label: "Staf Dukungan", hint: "Operasional" };
const chief: Option = { id: "2", label: "Kepala Operasional" };
type Search = (q: string | undefined) => Promise<Option[]>;

const found = (options: Option[]) => vi.fn<Search>(async () => options);
const trigger = () => page.getByRole("combobox", { name: "Jabatan" });
const input = () => page.getByRole("combobox", { name: "Cari" });
const option = (name: string) => page.getByRole("option", { name });

async function setup(search: Search, props: Record<string, unknown> = {}) {
  await render(ReferenceCombobox, {
    search,
    placeholder: "Pilih jabatan",
    "aria-label": "Jabatan",
    name: "position_id",
    ...props,
  });
}
const hidden = () => document.querySelector<HTMLInputElement>("input[name=position_id]")?.value;

test("opening loads the first options", async () => {
  const search = found([staff, chief]);
  await setup(search);
  expect(search).not.toHaveBeenCalled();
  await trigger().click();
  await expect.element(option("Staf Dukungan Operasional")).toBeVisible();
  expect(search.mock.calls).toEqual([[undefined]]);
});

test("the keyboard opens, picks, and keeps the label", async () => {
  await setup(found([staff, chief]));
  await userEvent.tab();
  await expect.element(trigger()).toHaveFocus();
  await userEvent.keyboard("{Enter}");
  await expect.element(input()).toHaveFocus();
  await expect.element(option("Kepala Operasional")).toBeVisible();
  await userEvent.keyboard("{ArrowDown}{Enter}");
  await expect.element(trigger()).toHaveTextContent("Kepala Operasional");
  await expect.element(trigger()).toHaveFocus();
  expect(hidden()).toBe("2");
});

test("Escape closes without a pick and gives the focus back", async () => {
  await setup(found([staff]));
  await trigger().click();
  await expect.element(input()).toHaveFocus();
  await userEvent.keyboard("{Escape}");
  await expect.element(input()).not.toBeInTheDocument();
  await expect.element(trigger()).toHaveFocus();
  await expect.element(trigger()).toHaveTextContent("Pilih jabatan");
});

test("typing searches after the pause, and a short text sends nothing", async () => {
  const search = found([staff]);
  await setup(search);
  await trigger().click();
  await input().fill("st");
  await expect.element(input()).toHaveAccessibleDescription("Ketik minimal 3 huruf atau angka");
  await input().fill("staf");
  await expect.poll(() => search.mock.calls).toEqual([[undefined], ["staf"]]);
});

test("a late answer does not replace a newer one", async () => {
  const answers: ((options: Option[]) => void)[] = [];
  const search = vi.fn<Search>(() => new Promise((resolve) => answers.push(resolve)));
  await setup(search);
  await trigger().click();
  await expect.element(page.getByText("Memuat…")).toBeVisible();
  await input().fill("kepala");
  await expect.poll(() => answers.length).toBe(2);
  answers[1]?.([chief]);
  await expect.element(option("Kepala Operasional")).toBeVisible();
  answers[0]?.([staff]);
  await expect.element(option("Kepala Operasional")).toBeVisible();
  await expect.element(option("Staf Dukungan Operasional")).not.toBeInTheDocument();
});

test("no match says so", async () => {
  await setup(found([]));
  await trigger().click();
  await expect.element(page.getByText("Tidak ada yang cocok.")).toBeVisible();
});

test("a failed load can be tried again", async () => {
  const search = found([staff]);
  search.mockRejectedValueOnce(new Error("network"));
  await setup(search);
  await trigger().click();
  await page.getByRole("button", { name: "Coba lagi" }).click();
  await expect.element(option("Staf Dukungan Operasional")).toBeVisible();
  expect(search).toHaveBeenCalledTimes(2);
});

test("the stored label shows, and the empty row clears the value", async () => {
  await setup(found([staff]), {
    value: "9",
    selectedLabel: "Jabatan lama",
    emptyLabel: "Semua jabatan",
  });
  await expect.element(trigger()).toHaveTextContent("Jabatan lama");
  expect(hidden()).toBe("9");
  await trigger().click();
  await option("Semua jabatan").click();
  await expect.element(trigger()).toHaveTextContent("Semua jabatan");
  expect(hidden()).toBe("");
});

test("a disabled choice cannot open", async () => {
  await setup(found([staff]), { disabled: true });
  await expect.element(trigger()).toBeDisabled();
});

test("a local list filters on every letter and offers to create the typed text", async () => {
  const search = found([staff]);
  const onCreate = vi.fn();
  await setup(search, {
    local: true,
    create: { label: (text: string) => `Buat posisi “${text}”`, run: onCreate },
  });
  await trigger().click();
  await input().fill("qa");
  await expect.poll(() => search.mock.calls).toEqual([[undefined], ["qa"]]);
  await expect.element(input()).not.toHaveAccessibleDescription();
  await option("Buat posisi “qa”").click();
  expect(onCreate).toHaveBeenCalledWith("qa");
  await expect.element(input()).not.toBeInTheDocument();
});

test("a screen can name the empty and the failed case", async () => {
  const search = found([]);
  search.mockRejectedValueOnce(new Error("network"));
  await setup(search, {
    emptyText: "Tidak ada kota yang cocok.",
    failedText: "Daftar kota gagal.",
  });
  await trigger().click();
  await expect.element(page.getByText("Daftar kota gagal.")).toBeVisible();
  await page.getByRole("button", { name: "Coba lagi" }).click();
  await expect.element(page.getByText("Tidak ada kota yang cocok.")).toBeVisible();
});

test("the search box has the hint that the screen gives, and none without it", async () => {
  await setup(found([staff]), { searchPlaceholder: "Cari jabatan" });
  await trigger().click();
  await expect.element(input()).toHaveAttribute("placeholder", "Cari jabatan");
});

test("without a hint the search box has no placeholder", async () => {
  await setup(found([staff]));
  await trigger().click();
  await expect.element(input()).not.toHaveAttribute("placeholder");
});

test("autoOpen opens the list at once", async () => {
  const search = found([staff]);
  await setup(search, { autoOpen: true });
  await expect.element(option("Staf Dukungan Operasional")).toBeVisible();
  expect(search.mock.calls).toEqual([[undefined]]);
});
