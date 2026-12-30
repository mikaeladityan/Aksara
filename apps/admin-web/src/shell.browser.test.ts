import { QueryClient } from "@tanstack/svelte-query";
import { createRawSnippet } from "svelte";
import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";
import { page, userEvent } from "vitest/browser";
import { render } from "vitest-browser-svelte";
import AppShell from "#lib/components/shell/app-shell.svelte";
import { endSession, signOutSubmit } from "#lib/components/shell/sign-out.ts";
import "./app.css";

const html = document.documentElement;
beforeEach(() => {
  html.className = "";
});
afterEach(() => vi.unstubAllGlobals());

const actor = { name: "Budi", email: "budi@example.test", permissions: [], references: [] };
const children = createRawSnippet(() => ({ render: () => "<h1>Isi halaman</h1>" }));

async function renderShell(sidebar: "open" | "collapsed" = "open", width = 1280) {
  await page.viewport(width, 800);
  await render(AppShell, { actor, sidebar, onSignedOut: () => {}, children });
}

function answers(status: number) {
  const fetch = vi.fn<(url: string, init?: RequestInit) => Promise<Response>>(
    async () => new Response(null, { status }),
  );
  vi.stubGlobal("fetch", fetch);
  return fetch;
}
const sent = (fetch: ReturnType<typeof answers>) =>
  fetch.mock.calls.map(([url, init]) => `${url} ${String(init?.body)}`);

const nav = () => page.getByRole("navigation", { name: "Menu utama" });

async function chooseTheme(name: string) {
  await page.getByRole("button", { name: /^Menu akun/ }).click();
  await page.getByRole("menuitemradio", { name }).click();
}

describe("sidebar", () => {
  test.each(["{Meta>}b{/Meta}", "{Control>}b{/Control}"])(
    "%s collapses it and saves the choice",
    async (keys) => {
      const fetch = answers(204);
      await renderShell();
      await expect.element(page.getByRole("button", { name: "Ciutkan menu" })).toBeVisible();

      await userEvent.keyboard(keys);
      await expect.element(page.getByRole("button", { name: "Lebarkan menu" })).toBeVisible();
      await userEvent.keyboard(keys);
      await expect.element(page.getByRole("button", { name: "Ciutkan menu" })).toBeVisible();

      expect(sent(fetch)).toEqual([
        '/bff/preferences {"sidebar":"collapsed"}',
        '/bff/preferences {"sidebar":"open"}',
      ]);
    },
  );

  test("starts as the server says and keeps the name of each link", async () => {
    await renderShell("collapsed");
    await expect.element(page.getByRole("button", { name: "Lebarkan menu" })).toBeVisible();
    await expect.element(nav().getByRole("link", { name: "Beranda" })).toBeVisible();
  });

  test("the phone sheet opens with a title and returns the focus", async () => {
    await renderShell("open", 390);
    const button = page.getByRole("button", { name: "Buka menu" });
    await button.click();
    const sheet = page.getByRole("dialog", { name: "Menu" });
    await expect.element(sheet.getByRole("link", { name: "Beranda" })).toBeVisible();

    await userEvent.keyboard("{Escape}");
    await expect.element(sheet).not.toBeInTheDocument();
    await expect.element(button).toHaveFocus();
  });
});

describe("theme", () => {
  test("the three themes are one group named Tema", async () => {
    await renderShell();
    await page.getByRole("button", { name: /^Menu akun/ }).click();
    const group = page.getByRole("group", { name: "Tema" });
    await expect.element(group.getByRole("menuitemradio", { name: "Gelap" })).toBeVisible();
    await expect.element(group.getByText("Tema", { exact: true })).toBeVisible();
  });

  test("changes the class of the page at once", async () => {
    const fetch = answers(204);
    await renderShell();
    await chooseTheme("Gelap");
    expect(html.classList.contains("dark")).toBe(true);
    // The menu stays open after a choice.
    await page.getByRole("menuitemradio", { name: "Ikuti sistem" }).click();
    expect(html.className).toBe("");
    expect(sent(fetch)).toEqual([
      '/bff/preferences {"theme":"dark"}',
      '/bff/preferences {"theme":"system"}',
    ]);
  });

  test("goes back when the choice cannot be saved", async () => {
    answers(503);
    html.className = "light";
    await renderShell();
    await chooseTheme("Gelap");
    await expect.poll(() => html.className).toBe("light");
  });
});

describe("sign-out", () => {
  test("Keluar is a POST to /logout", async () => {
    const fetch = vi.fn(() => new Promise<Response>(() => {}));
    vi.stubGlobal("fetch", fetch);
    await renderShell();
    await page.getByRole("button", { name: /^Menu akun/ }).click();
    await page.getByRole("menuitem", { name: "Keluar" }).click();

    await expect.poll(() => fetch.mock.calls.length).toBe(1);
    const [url, init] = fetch.mock.calls[0] as unknown as [URL, RequestInit]; // reason: the call of the form
    expect(url.pathname).toBe("/logout");
    expect(init.method).toBe("POST");
  });

  test.each([
    ["redirect", 0, 1],
    ["error", 1, 0],
  ])("a %s answer leaves %i queries", async (type, left, told) => {
    const client = new QueryClient();
    client.setQueryData(["accounts"], ["data of Budi"]);
    const tabs = { signedOut: vi.fn() };
    const update = vi.fn(async () => {});
    const submit = signOutSubmit(() => endSession(client, tabs));
    const done = await submit({} as never); // reason: the function reads no argument
    await done?.({ result: { type }, update } as never); // reason: the parts that the function reads

    expect(client.getQueryCache().getAll()).toHaveLength(left);
    expect(tabs.signedOut).toHaveBeenCalledTimes(told);
    expect(update).toHaveBeenCalledOnce();
  });
});
