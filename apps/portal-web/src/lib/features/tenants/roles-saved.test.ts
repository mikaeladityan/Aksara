// A change of the own roles reaches the other tabs (FD10). The real tab channel carries the message.
import { QueryClient } from "@tanstack/svelte-query";
import { afterEach, expect, test, vi } from "vitest";
import { connectTabs } from "#lib/query/tabs.ts";
import { rolesSaved } from "./roles-saved.ts";

const open: { close: () => void }[] = [];
afterEach(() => {
  for (const tabs of open.splice(0)) tabs.close();
  vi.unstubAllGlobals();
});

async function save(own: boolean) {
  const reload = vi.fn();
  vi.stubGlobal("location", { reload });
  const [here, there] = [1, 2].map(() => connectTabs(new QueryClient(), "portal", "a"));
  open.push(here!, there!);
  const done: string[] = [];
  await rolesSaved(own, {
    reloadOtherTabs: here!.tenantChanged,
    readAgain: async () => void done.push("read"),
    refreshLists: () => void done.push("refresh"),
  });
  // A later message arrives after every earlier one.
  const marker = new BroadcastChannel("aksara-portal");
  const arrived = new Promise((resolve) => (marker.onmessage = resolve));
  here!.refresh(["marker"]);
  await arrived;
  marker.close();
  return { reload, done };
}

test("a change of the own roles loads the other tabs again, and reads this page again", async () => {
  const { reload, done } = await save(true);
  await expect.poll(() => reload.mock.calls.length).toBe(1);
  expect(done).toEqual(["read", "refresh"]);
});

test("a change of another member loads no tab again", async () => {
  const { reload, done } = await save(false);
  await new Promise((resolve) => setTimeout(resolve, 50));
  expect(reload).not.toHaveBeenCalled();
  expect(done).toEqual(["refresh"]);
});
