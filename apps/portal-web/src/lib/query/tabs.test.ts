import { QueryClient } from "@tanstack/svelte-query";
import { afterEach, expect, test, vi } from "vitest";
import { connectTabs } from "./tabs.ts";

const open: { close: () => void }[] = [];
afterEach(() => {
  for (const tabs of open.splice(0)) tabs.close();
  vi.unstubAllGlobals();
});

function tab(account: string) {
  const client = new QueryClient();
  const invalidate = vi.spyOn(client, "invalidateQueries");
  const tabs = connectTabs(client, "portal", account);
  open.push(tabs);
  return { tabs, invalidate };
}

test("a change refreshes the same key in the other tabs (FD10)", async () => {
  const first = tab("a");
  const second = tab("a");
  first.tabs.refresh(["sessions"]);
  await expect.poll(() => second.invalidate.mock.calls).toEqual([[{ queryKey: ["sessions"] }]]);
});

test("a sign-out loads the other tabs again, so their cache is gone (FD05)", async () => {
  const reload = vi.fn();
  vi.stubGlobal("location", { reload });
  const first = tab("a");
  tab("a");
  first.tabs.signedOut();
  await expect.poll(() => reload.mock.calls.length).toBe(1);
});

test("a switch of the Lembaga loads the other tabs again (FD10)", async () => {
  const reload = vi.fn();
  vi.stubGlobal("location", { reload });
  const first = tab("a");
  const second = tab("a");
  first.tabs.tenantChanged();
  await expect.poll(() => reload.mock.calls.length).toBe(1);
  // The message goes to the other tabs, never back to the sender.
  expect(second.invalidate).not.toHaveBeenCalled();
});

test("another account in one tab loads the older tabs again (FD05)", async () => {
  const reload = vi.fn();
  vi.stubGlobal("location", { reload });
  tab("a");
  tab("b");
  await expect.poll(() => reload.mock.calls.length).toBe(1);
});
