import { superValidate } from "sveltekit-superforms";
import { zod4 } from "sveltekit-superforms/adapters";
import { afterEach, describe, expect, test, vi } from "vitest";
import { page, userEvent } from "vitest/browser";
import { render } from "vitest-browser-svelte";
import PasswordSheet from "#lib/features/auth/components/password-sheet.svelte";
import RecoverySheet from "#lib/features/auth/components/recovery-sheet.svelte";
import SessionTable from "#lib/features/auth/components/session-table.svelte";
import { changePasswordForm, codeForm } from "#lib/features/auth/schema.ts";

afterEach(() => vi.unstubAllGlobals());

// Kit reads an action answer only in a started app, so the round trips belong to the UAT run.
const pending = () => {
  const fetch = vi.fn<(url: URL, init: RequestInit) => Promise<Response>>(
    () => new Promise<Response>(() => {}),
  );
  vi.stubGlobal("fetch", fetch);
  return fetch;
};

/** A button outside the sheet, to prove that the focus comes back to it. */
function opener() {
  const button = document.createElement("button");
  button.textContent = "Pembuka";
  document.body.append(button);
  button.focus();
  return button;
}

describe("password sheet", () => {
  async function open() {
    const button = opener();
    const data = await superValidate(zod4(changePasswordForm), { id: "password" });
    const onClose = vi.fn();
    const screen = await render(PasswordSheet, {
      data,
      email: "budi@example.test",
      open: true,
      onClose,
      onChanged: vi.fn(),
    });
    await expect.element(page.getByRole("dialog", { name: "Ganti password" })).toBeVisible();
    return { onClose, screen, button };
  }

  test("an untouched form closes without a question", async () => {
    const { onClose } = await open();
    await userEvent.keyboard("{Escape}");
    await expect.poll(() => onClose.mock.calls.length).toBe(1);
    await expect.element(page.getByRole("alertdialog")).not.toBeInTheDocument();
  });

  test.each(["Batal", "Tutup"])("a changed form asks before %s drops it", async (name) => {
    const { onClose } = await open();
    await page.getByRole("textbox", { name: "Password sekarang" }).fill("half typed");
    await page.getByRole("button", { name }).click();

    const question = page.getByRole("alertdialog", { name: "Buang perubahan?" });
    await expect.element(question).toBeVisible();
    await question.getByRole("button", { name: "Batal" }).click();
    await expect.element(question).not.toBeInTheDocument();
    await expect
      .element(page.getByRole("textbox", { name: "Password sekarang" }))
      .toHaveValue("half typed");
    expect(onClose).not.toHaveBeenCalled();

    await page.getByRole("button", { name }).click();
    await question.getByRole("button", { name: "Buang" }).click();
    await expect.poll(() => onClose.mock.calls.length).toBe(1);
  });

  test("an empty form says what is missing and posts nothing", async () => {
    const fetch = pending();
    await open();
    await page.getByRole("button", { name: "Simpan" }).click();
    await expect.element(page.getByText("Isi password sekarang.")).toBeVisible();
    await expect.element(page.getByText("Ulangi password baru.")).toBeVisible();
    expect(fetch).not.toHaveBeenCalled();
  });

  test("the focus returns to the button that opened it", async () => {
    const { screen, button } = await open();
    await screen.rerender({ open: false });
    await expect.element(button).toHaveFocus();
    button.remove();
  });
});

describe("recovery sheet", () => {
  const codes = Array.from({ length: 10 }, (_, index) => `code-${index}`);

  test("the new codes keep the sheet open until the check mark", async () => {
    const data = await superValidate(zod4(codeForm), { id: "recovery" });
    const onClose = vi.fn();
    const props = { data, open: true, codes, onCodes: vi.fn(), onClose, onChanged: vi.fn() };
    await render(RecoverySheet, props);
    await expect.element(page.getByText("code-9")).toBeVisible();

    const warning = page.getByText("Centang dulu setelah kode tersimpan.");
    await userEvent.keyboard("{Escape}");
    await expect.element(warning).toBeVisible();
    await page.getByRole("button", { name: "Tutup" }).click();
    await page.getByRole("button", { name: "Selesai" }).click();
    expect(onClose).not.toHaveBeenCalled();
    await expect.element(page.getByRole("alertdialog")).not.toBeInTheDocument();

    await page.getByRole("checkbox", { name: "Saya sudah menyimpan kode ini" }).click();
    await page.getByRole("button", { name: "Selesai" }).click();
    await expect.poll(() => onClose.mock.calls.length).toBe(1);
  });

  test("a typed code asks before it is dropped", async () => {
    const data = await superValidate(zod4(codeForm), { id: "recovery" });
    const onClose = vi.fn();
    const props = { data, open: true, codes: undefined, onCodes: vi.fn(), onClose };
    await render(RecoverySheet, { ...props, onChanged: vi.fn() });
    await page.getByRole("textbox", { name: "Kode 6 digit" }).fill("123");
    await userEvent.keyboard("{Escape}");
    await expect.element(page.getByRole("alertdialog", { name: "Buang perubahan?" })).toBeVisible();
    expect(onClose).not.toHaveBeenCalled();
  });
});

describe("session table", () => {
  const rows = [
    {
      id: "0197b1c2-0000-7000-8000-000000000001",
      current: true,
      device: "Chrome di macOS",
      ip: "10.0.0.1",
      created_at: "2026-12-30T01:00:00Z",
      last_seen_at: "2026-12-30T02:00:00Z",
    },
    {
      id: "0197b1c2-0000-7000-8000-000000000002",
      current: false,
      device: "Safari di iOS",
      ip: null,
      created_at: "2026-12-29T01:00:00Z",
      last_seen_at: "2026-12-29T02:00:00Z",
    },
  ];
  const props = { rows, failed: false, fetching: false, onRetry: vi.fn(), onEnded: vi.fn() };
  const table = () => page.getByRole("table");

  test("shows skeleton rows before the first answer", async () => {
    await render(SessionTable, { ...props, rows: undefined, fetching: true });
    await expect.element(table()).toHaveAttribute("aria-busy", "true");
    await expect.element(page.getByRole("button", { name: "Akhiri" })).not.toBeInTheDocument();
  });

  test("a failed load offers Coba lagi", async () => {
    const onRetry = vi.fn();
    await render(SessionTable, { ...props, rows: undefined, failed: true, onRetry });
    await expect.element(page.getByText("Sesi belum bisa dimuat.")).toBeVisible();
    await page.getByRole("button", { name: "Coba lagi" }).click();
    expect(onRetry).toHaveBeenCalledOnce();
  });

  test("keeps the old rows while it loads again", async () => {
    await render(SessionTable, { ...props, fetching: true });
    await expect.element(table()).toHaveAttribute("aria-busy", "true");
    await expect.element(page.getByText("Safari di iOS")).toBeVisible();
  });

  test("only the other sessions can end, after a question", async () => {
    const fetch = pending();
    await render(SessionTable, props);

    await expect.element(page.getByText("Sesi ini")).toBeVisible();
    const end = page.getByRole("button", { name: "Akhiri sesi di Safari di iOS" });
    await expect.element(end).toHaveTextContent("Akhiri");
    expect(page.getByRole("button", { name: /Akhiri/ }).elements()).toHaveLength(1);
    await end.click();

    const question = page.getByRole("alertdialog", { name: "Akhiri sesi di Safari di iOS?" });
    await expect.element(question.getByText("Perangkat itu harus masuk lagi.")).toBeVisible();
    expect(fetch).not.toHaveBeenCalled();
    await question.getByRole("button", { name: "Akhiri sesi" }).click();

    await expect.poll(() => fetch.mock.calls.length).toBe(1);
    expect(String(fetch.mock.calls[0]?.[1].body)).toBe(`id=${rows[1]?.id}`);
  });
});
