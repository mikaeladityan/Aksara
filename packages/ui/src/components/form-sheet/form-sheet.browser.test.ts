import { expect, test, vi } from "vitest";
import { page, userEvent } from "vitest/browser";
import { render } from "vitest-browser-svelte";
import "#ui/styles.css";
import Fixture from "./form-sheet.fixture.svelte";

const opener = () => page.getByRole("button", { name: "Akun baru" });
const sheet = () => page.getByRole("dialog", { name: "Akun baru" });
const question = () => page.getByRole("alertdialog", { name: "Buang perubahan?" });

test("an unchanged sheet closes at once and gives the focus back", async () => {
  const onClose = vi.fn();
  await render(Fixture, { onClose });
  await opener().click();
  await expect.element(sheet()).toBeVisible();
  await userEvent.keyboard("{Escape}");
  await expect.element(sheet()).not.toBeInTheDocument();
  await expect.element(opener()).toHaveFocus();
  expect(onClose).toHaveBeenCalledOnce();
});

test("a draft asks first; Batal keeps it, Buang drops it and returns the focus", async () => {
  const onClose = vi.fn();
  await render(Fixture, { onClose });
  await opener().click();
  await page.getByRole("textbox", { name: "Nama" }).fill("Hana");
  await userEvent.keyboard("{Escape}");
  await expect.element(question()).toBeVisible();
  await question().getByRole("button", { name: "Batal" }).click();
  await expect.element(page.getByRole("textbox", { name: "Nama" })).toHaveValue("Hana");
  expect(onClose).not.toHaveBeenCalled();

  await sheet().getByRole("button", { name: "Batal" }).click();
  await question().getByRole("button", { name: "Buang" }).click();
  await expect.element(sheet()).not.toBeInTheDocument();
  await expect.element(opener()).toHaveFocus();
  expect(onClose).toHaveBeenCalledOnce();
});

test("intercept keeps the sheet open", async () => {
  const onClose = vi.fn();
  await render(Fixture, { onClose, intercept: () => true });
  await opener().click();
  await userEvent.keyboard("{Escape}");
  await expect.element(sheet()).toBeVisible();
  expect(onClose).not.toHaveBeenCalled();
});

test("a notice shows above the form", async () => {
  await render(Fixture, { withNotice: true });
  await opener().click();
  await expect.element(page.getByText("Data ini sudah berubah.")).toBeVisible();
});

const long = "N".repeat(100); // one word: nothing to break at
const fits = (element: Element) => element.scrollWidth <= element.clientWidth;

test("a long title and help text wrap inside the sheet", async () => {
  await page.viewport(1280, 800);
  await render(Fixture, { title: long, help: long });
  await opener().click();
  await expect.element(page.getByRole("dialog")).toBeVisible();
  expect(fits(page.getByRole("dialog").element())).toBe(true);
});
