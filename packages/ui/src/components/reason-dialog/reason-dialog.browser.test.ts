import { expect, test, vi } from "vitest";
import { page, userEvent } from "vitest/browser";
import { render } from "vitest-browser-svelte";
import "#ui/styles.css";
import Fixture from "./reason-dialog.fixture.svelte";

const dialog = () => page.getByRole("alertdialog", { name: "Tangguhkan akun Budi?" });
const reason = () => page.getByRole("textbox", { name: "Alasan", exact: true });
const verb = () => page.getByRole("button", { name: "Tangguhkan", exact: true });

test("the verb submits the reason and the extra fields with the caller's form", async () => {
  const onSubmit = vi.fn();
  await render(Fixture, { onSubmit, withFields: true });
  await expect.element(dialog()).toBeVisible();
  await expect
    .element(dialog())
    .toHaveAccessibleDescription("Semua sesi berakhir dan akun tidak bisa masuk.");
  await reason().fill("Pindah tim");
  await verb().click();
  expect(onSubmit).toHaveBeenCalledWith({ reason: "Pindah tim", version: "3" });
});

test("the reason is required, limited to 500 characters, and shows its error", async () => {
  await render(Fixture, { reasonError: "Alasan minimal 3 karakter." });
  await expect.element(reason()).toHaveAttribute("maxlength", "500");
  await expect.element(reason()).toHaveAttribute("aria-required", "true");
  await expect.element(reason()).toHaveAttribute("aria-invalid", "true");
  await expect
    .element(reason())
    .toHaveAccessibleDescription("3 sampai 500 karakter. Alasan minimal 3 karakter.");
});

test("a caller can raise the minimum and add a note under the field", async () => {
  await render(Fixture, { min: 5, note: "Jangan tulis nama atau email." });
  await expect
    .element(reason())
    .toHaveAccessibleDescription("5 sampai 500 karakter. Jangan tulis nama atau email.");
});

test("Escape and Batal close without a question, a click outside does nothing", async () => {
  const onClose = vi.fn();
  const escaped = await render(Fixture, { onClose });
  await reason().fill("Sebagian alasan");
  await userEvent.click(document.body, { position: { x: 5, y: 5 } });
  await expect.element(dialog()).toBeVisible();
  expect(onClose).not.toHaveBeenCalled();
  await userEvent.keyboard("{Escape}");
  await expect.element(dialog()).not.toBeInTheDocument();
  expect(onClose).toHaveBeenCalledOnce();
  await escaped.unmount();

  const onSubmit = vi.fn();
  const onCancel = vi.fn();
  await render(Fixture, { onClose: onCancel, onSubmit });
  await page.getByRole("button", { name: "Batal" }).click();
  await expect.element(dialog()).not.toBeInTheDocument();
  expect(onCancel).toHaveBeenCalledOnce();
  expect(onSubmit).not.toHaveBeenCalled();
});

test("blocked and submitting disable the verb", async () => {
  const first = await render(Fixture, { blocked: true });
  await expect.element(verb()).toBeDisabled();
  await first.unmount();

  await render(Fixture, { submitting: true });
  await expect.element(verb()).toBeDisabled();
  await expect.element(verb()).toHaveAttribute("aria-busy", "true");
});

test("a message takes the focus and can offer a reload", async () => {
  const onReload = vi.fn();
  await render(Fixture, { message: "Status data sudah berubah.", onReload });
  await expect
    .element(page.getByRole("alert"))
    .toHaveTextContent("Status data sudah berubah. Muat ulang");
  await expect.element(page.getByRole("alert")).toHaveFocus();
  await page.getByRole("button", { name: "Muat ulang" }).click();
  expect(onReload).toHaveBeenCalledOnce();
});

const long = "N".repeat(100); // one word: nothing to break at
const fits = (element: Element) => element.scrollWidth <= element.clientWidth;

test("a long name wraps in the title, the consequence, and the hint", async () => {
  await page.viewport(1280, 800);
  await render(Fixture, { title: `Tutup ${long}?`, consequence: long, note: `Ketik “${long}”.` });
  const box = page.getByRole("alertdialog").element();
  expect(fits(box)).toBe(true);
  const edge = box.getBoundingClientRect();
  for (const name of ["Batal", "Tangguhkan"]) {
    const button = page
      .getByRole("button", { name, exact: true })
      .element()
      .getBoundingClientRect();
    expect(button.left).toBeGreaterThanOrEqual(edge.left);
    expect(button.right).toBeLessThanOrEqual(edge.right);
  }
});
