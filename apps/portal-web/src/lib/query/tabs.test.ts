import { QueryClient, QueryObserver } from "@tanstack/svelte-query";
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
  return { client, tabs, invalidate };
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

/** A query with a screen that shows it: `data` is what the screen holds. */
function screen(client: QueryClient) {
  const observer = new QueryObserver<string>(client, {
    queryKey: ["members"],
    queryFn: () => new Promise<string>(() => {}),
    staleTime: Infinity,
  });
  client.setQueryData(["members"], "Sari Guru");
  open.push({ close: observer.subscribe(() => {}) });
  return () => observer.getCurrentResult().data;
}

test("a tab that keeps its draft after a switch still hears a sign-out, and drops the names (FD05)", async () => {
  const reload = vi.fn(); // the person stays: the page does not load again
  vi.stubGlobal("location", { reload });
  const first = tab("a");
  const second = tab("a");
  const shown = screen(second.client);

  first.tabs.tenantChanged();
  await expect.poll(() => reload.mock.calls.length).toBe(1);
  expect(shown()).toBe("Sari Guru");

  first.tabs.signedOut();
  await expect.poll(() => reload.mock.calls.length).toBe(2);
  expect(shown()).toBeUndefined();
  expect(second.client.getQueryData(["members"])).toBeUndefined();
});

test("another account drops the data before the tab loads again (FD05)", async () => {
  const older = tab("a");
  const shown = screen(older.client);
  const atReload: unknown[] = [];
  vi.stubGlobal("location", { reload: vi.fn(() => atReload.push(shown())) });
  tab("b");
  await expect.poll(() => atReload).toEqual([undefined]);
});
