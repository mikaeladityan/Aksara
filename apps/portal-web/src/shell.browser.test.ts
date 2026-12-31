import { createRawSnippet } from "svelte";
import { describe, expect, test, vi } from "vitest";
import { page, userEvent } from "vitest/browser";
import { render } from "vitest-browser-svelte";
import AppShell from "#lib/components/shell/app-shell.svelte";
import ProfileFacts from "#lib/features/auth/components/profile-facts.svelte";
import { TENANT_A } from "#lib/testing/tenants.ts";
import Home from "./home.fixture.svelte";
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

  test("shows the active Lembaga in the top bar", async () => {
    await page.viewport(1280, 800);
    const tenants = [{ id: TENANT_A, name: "Bimbel Cerdas" }];
    const active = { id: TENANT_A, permissions: [] };
    await render(AppShell, {
      actor,
      sidebar: "open",
      tenants,
      active,
      onSignedOut: vi.fn(),
      children,
    });
    await expect
      .element(page.getByRole("button", { name: "Lembaga: Bimbel Cerdas" }))
      .toBeVisible();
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

  test("Ctrl+B collapses the sidebar and the server keeps it", async () => {
    // Without a stub the save goes to the dev server of the test run, which has no session.
    const fetch = vi.fn().mockResolvedValue(new Response(null, { status: 204 }));
    vi.stubGlobal("fetch", fetch);
    await renderShell();
    await expect.element(page.getByRole("button", { name: "Ciutkan menu" })).toBeVisible();
    await userEvent.keyboard("{Control>}b{/Control}");
    await expect.element(page.getByRole("button", { name: "Lebarkan menu" })).toBeVisible();
    expect(fetch.mock.calls[0]?.[1].body).toBe('{"sidebar":"collapsed"}');
    vi.unstubAllGlobals();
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

/** Every element of the page stays in its parent, and nothing scrolls sideways. */
function outside() {
  const found = [...document.body.querySelectorAll<HTMLElement>("*")].filter((node) => {
    const parent = node.parentElement;
    const box = node.getBoundingClientRect();
    // A hidden element and a screen reader text have no box of their own.
    if (!parent || box.width <= 1 || node.closest(".sr-only")) return false;
    return box.right > parent.getBoundingClientRect().right + 1;
  });
  return found.map((node) => `${node.tagName} ${node.textContent?.slice(0, 20)}`);
}

const scrolls = (node: Element) => node.scrollWidth > node.clientWidth;

describe.each([1110, 1280])("a name of 120 characters without a space, %i px (X1)", (width) => {
  const long = { name: "N".repeat(120), email: "budi@example.test" };

  test("the top bar cuts it, the menu shows all of it", async () => {
    await page.viewport(width, 800);
    await render(AppShell, { actor: long, sidebar: "open", onSignedOut: vi.fn(), children });
    const button = page.getByRole("button", { name: /^Menu akun/ });
    await expect.element(button).toBeVisible();

    const header = document.querySelector("header")!;
    const crumbs = header.querySelector("nav")!;
    expect(crumbs.getBoundingClientRect().right).toBeLessThanOrEqual(
      button.element().getBoundingClientRect().left,
    );
    expect(scrolls(crumbs)).toBe(false);
    expect([scrolls(header), scrolls(document.documentElement)]).toEqual([false, false]);
    expect(outside()).toEqual([]);
    expect(getComputedStyle(button.element().querySelector("span")!).textOverflow).toBe("ellipsis");

    await button.click();
    const name = page.getByRole("menu").getByText(long.name);
    await expect.element(name).toBeVisible();
    expect(scrolls(name.element())).toBe(false);
  });

  test("the greeting and the account facts wrap it", async () => {
    await page.viewport(width, 800);
    await render(Home, { name: long.name, tenantName: "L".repeat(100) });
    await render(ProfileFacts, { ...long, googleLinked: false });

    for (const node of [
      page.getByRole("heading", { level: 1 }),
      page.getByRole("definition").first(),
    ]) {
      await expect.element(node).toBeVisible();
      expect(scrolls(node.element())).toBe(false);
    }
    expect(scrolls(document.documentElement)).toBe(false);
    expect(outside()).toEqual([]);
  });
});
