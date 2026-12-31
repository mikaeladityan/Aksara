// The page of an address whose id is none (FF05).
import { afterEach, expect, test, vi } from "vitest";
import { page } from "vitest/browser";
import "#lib/testing/styles.css";
import { render } from "vitest-browser-svelte";
import Fixture from "#lib/testing/page.fixture.svelte";
import Page from "./+page.svelte";

afterEach(() => vi.unstubAllGlobals());

test("shows that the invitation is not valid and sends no request", async () => {
  const fetch = vi.fn(async () => Response.json({ invitation: null }));
  vi.stubGlobal("fetch", fetch);
  await render(Fixture, { view: Page as never, given: { data: { id: null } } });
  await expect.element(page.getByText("Undangan ini sudah tidak berlaku.")).toBeVisible();
  expect(fetch).not.toHaveBeenCalled();
});
