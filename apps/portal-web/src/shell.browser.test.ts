import { createRawSnippet } from "svelte";
import { describe, expect, test, vi } from "vitest";
import { page, userEvent } from "vitest/browser";
import { render } from "vitest-browser-svelte";
import AppShell from "#lib/components/shell/app-shell.svelte";
import "./app.css";

const actor = { name: "Budi", email: "budi@example.test" };
const children = createRawSnippet(() => ({ render: () => "<h1>Isi halaman</h1>" }));

async function renderShell(width = 1280) {
  await page.viewport(width, 800);
  await render(AppShell, { actor, sidebar: "open", onSignedOut: vi.fn(), children });
}

describe("shell", () => {
  test("carries the name of the app and the account menu signs out with a POST", async () => {
    await renderShell();
    await expect.element(page.getByText("Portal", { exact: true })).toBeVisible();

    await page.getByRole("button", { name: /^Menu akun/ }).click();
    await expect.element(page.getByText("budi@example.test")).toBeVisible();
    await expect.element(page.getByRole("menuitem", { name: "Keluar" })).toBeVisible();
    await expect
      .element(page.getByRole("menuitem", { name: "Akun saya" }))
      .toHaveAttribute("href", "/account");
    await expect.element(page.getByRole("menuitemradio", { name: "Ikuti sistem" })).toBeVisible();

    const form = document.querySelector("form");
    expect([form?.method, form?.getAttribute("action")]).toEqual(["post", "/logout"]);
  });

  test("the theme changes at once and the server keeps it", async () => {
    const fetch = vi.fn().mockResolvedValue(new Response(null, { status: 204 }));
    vi.stubGlobal("fetch", fetch);
    await renderShell();
    await page.getByRole("button", { name: /^Menu akun/ }).click();
    await page.getByRole("menuitemradio", { name: "Gelap" }).click();
    await expect.poll(() => document.documentElement.classList.contains("dark")).toBe(true);
    expect(fetch.mock.calls[0]?.[1].body).toBe('{"theme":"dark"}');
    document.documentElement.classList.remove("dark");
    vi.unstubAllGlobals();
  });

  test("Ctrl+B collapses the sidebar", async () => {
    await renderShell();
    await expect.element(page.getByRole("button", { name: "Ciutkan menu" })).toBeVisible();
    await userEvent.keyboard("{Control>}b{/Control}");
    await expect.element(page.getByRole("button", { name: "Lebarkan menu" })).toBeVisible();
  });

  test("the phone sheet opens with a title and returns the focus", async () => {
    await renderShell(390);
    const button = page.getByRole("button", { name: "Buka menu" });
    await button.click();
    const sheet = page.getByRole("dialog", { name: "Menu" });
    await expect.element(sheet.getByRole("link", { name: "Beranda" })).toBeVisible();

    await userEvent.keyboard("{Escape}");
    await expect.element(sheet).not.toBeInTheDocument();
    await expect.element(button).toHaveFocus();
  });
});
