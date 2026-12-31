import { afterEach, expect, test, vi } from "vitest";
import { page, userEvent } from "vitest/browser";
import { render } from "vitest-browser-svelte";
import "#ui/styles.css";
import SecretOnce from "./secret-once.svelte";

const dialog = () => page.getByRole("dialog", { name: "Password sementara" });
const props = (onClose = vi.fn()) => ({
  open: true,
  title: "Password sementara",
  help: "Serahkan lewat saluran lain.",
  value: "Rahasia-12345",
  onClose,
});

afterEach(() => vi.restoreAllMocks());

test("closes only by its button", async () => {
  const onClose = vi.fn();
  await render(SecretOnce, props(onClose));
  await expect.element(dialog()).toBeVisible();
  await expect.element(page.getByText("Rahasia-12345")).toBeVisible();
  await userEvent.keyboard("{Escape}");
  await userEvent.click(document.body, { position: { x: 5, y: 5 } });
  await expect.element(dialog()).toBeVisible();
  expect(onClose).not.toHaveBeenCalled();
  await expect.element(page.getByRole("button", { name: "Tutup" })).toBeVisible();
  await page.getByRole("button", { name: "Tutup" }).click();
  expect(onClose).toHaveBeenCalledOnce();
});

test("Salin copies the value and says so", async () => {
  const write = vi.spyOn(navigator.clipboard, "writeText").mockResolvedValue();
  await render(SecretOnce, props());
  await page.getByRole("button", { name: "Salin" }).click();
  expect(write).toHaveBeenCalledWith("Rahasia-12345");
  await expect.element(page.getByRole("status")).toHaveTextContent("Disalin.");
});

test("a refused copy tells the operator to copy by hand", async () => {
  vi.spyOn(navigator.clipboard, "writeText").mockRejectedValue(new Error("denied"));
  await render(SecretOnce, props());
  await page.getByRole("button", { name: "Salin" }).click();
  await expect
    .element(page.getByRole("status"))
    .toHaveTextContent("Tidak bisa menyalin otomatis. Pilih teksnya lalu salin sendiri.");
});

test("keeps what it shows while it closes, and nothing after", async () => {
  const style = document.createElement("style");
  style.textContent =
    "@keyframes leave { to { opacity: 0.5 } } [data-state=closed] { animation: leave 400ms }";
  document.head.append(style);
  const { rerender } = await render(SecretOnce, props());
  await expect.element(dialog()).toBeVisible();
  await rerender({ open: false, title: "Password untuk undefined", value: "" });
  const closing = document.querySelector('[role="dialog"]');
  expect(closing?.textContent).toContain("Password sementara");
  expect(closing?.textContent).toContain("Rahasia-12345");
  expect(closing?.textContent).not.toContain("undefined");
  await expect.poll(() => document.querySelector('[role="dialog"]')).toBeNull();
  expect(document.body.textContent).not.toContain("Rahasia-12345");
  style.remove();
});

test("a long name in the title and the help wraps inside the dialog", async () => {
  const long = "N".repeat(100);
  await page.viewport(1280, 800);
  await render(SecretOnce, { ...props(), title: long, help: long });
  const box = page.getByRole("dialog").element();
  expect(box.scrollWidth).toBeLessThanOrEqual(box.clientWidth);
});
