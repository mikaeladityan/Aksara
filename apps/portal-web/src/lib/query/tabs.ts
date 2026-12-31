import { type QueryClient, type QueryKey, useQueryClient } from "@tanstack/svelte-query";
import { createContext } from "svelte";

type TabMessage = { account: string; keys: QueryKey[]; reload?: boolean };
export type Refresh = (...keys: QueryKey[]) => void;

/** `refresh(key)` after a mutation: this tab, and every other tab of the same person (FD05, FD10). */
export const [useRefresh, setRefresh] = createContext<Refresh>();

/** After a change of the own roles: the other tabs hold old keys, and load again. This tab stays (FD10). */
export const [useTabsReload, setTabsReload] = createContext<() => void>();

/** After a switch, a leave, or a close: drops the cache, tells the other tabs, and opens `path` (FD05, FD10). */
export const [useTenantChange, setTenantChange] =
  createContext<(path: "/" | "/lembaga", notice?: string) => Promise<void>>();

/** `clear()` alone leaves the last data on screen: each screen hears of a reset. */
function forget(client: QueryClient) {
  for (const query of client.getQueryCache().getAll()) query.reset();
  client.clear();
}

export function connectTabs(
  client: QueryClient,
  app: string,
  account: string,
): { refresh: Refresh; tenantChanged: () => void; signedOut: () => void; close: () => void } {
  const invalidate = (keys: QueryKey[]) => {
    for (const queryKey of keys) void client.invalidateQueries({ queryKey });
  };
  const channel = new BroadcastChannel(`aksara-${app}`);
  channel.onmessage = ({ data }: MessageEvent<TabMessage>) => {
    if (data.account === account && !data.reload) {
      invalidate(data.keys);
      return;
    }
    // The cookie of the browser belongs to somebody else now, or the session is on another Lembaga. This page would show
    // one and act as another, so load it again. A page with a draft asks first, and the person can stay. So the tab
    // keeps listening: a later sign-out must still reach it. Each message asks for one reload, so there is no loop.
    // Nobody of this account is signed in here any more: no name of its data stays on screen (FD05).
    if (data.account !== account) forget(client);
    location.reload();
  };
  // Tell the tabs that are open already who is signed in.
  channel.postMessage({ account, keys: [] } satisfies TabMessage);
  return {
    refresh: (...keys) => {
      invalidate(keys);
      channel.postMessage({ account, keys } satisfies TabMessage);
    },
    tenantChanged: () =>
      channel.postMessage({ account, keys: [], reload: true } satisfies TabMessage),
    signedOut: () => channel.postMessage({ account: "", keys: [] } satisfies TabMessage),
    close: () => channel.close(),
  };
}

export { useQueryClient };
