import { BffError } from "@aksara/web-core/bff";
import { QueryCache, QueryClient } from "@tanstack/svelte-query";
import { browser } from "$app/env";
import { goto } from "$app/navigation";
import { resolve } from "$app/paths";
import { loginQuery } from "./session-end.ts";

const make = (): QueryClient => {
  const client = new QueryClient({
    queryCache: new QueryCache({
      onError: (cause) => {
        if (!browser || !(cause instanceof BffError) || cause.status !== 401) return;
        client.clear();
        void goto(resolve(`/login?${loginQuery(new URL(location.href))}`));
      },
    }),
    defaultOptions: {
      queries: {
        enabled: browser, // the server renders what +page.ts awaited, and starts nothing itself
        staleTime: 30_000,
        // Our server answered: the same question gets the same answer. Repeat only a lost network.
        retry: (count, cause) => !(cause instanceof BffError) && count < 2,
      },
    },
  });
  return client;
};

// One client for the life of the tab: a layout load runs again, and the provider keeps the first client that it got.
// On the server the module is shared by all people, so every request makes its own (FA07).
const tabClient = browser ? make() : undefined;

export const getQueryClient = () => tabClient ?? make();

// The account belongs to its client, so the server cannot mix two people here either (FA07).
const accounts = new WeakMap<QueryClient, string | undefined>();

/**
 * Call it in the layout load of the signed-in pages, before any page loads. The client lives as long as the tab, and a
 * tab can see two accounts: the second one must not find the data of the first (FD05).
 */
export function useAccount(client: QueryClient, id: string | undefined) {
  if (accounts.get(client) === id) return;
  client.clear();
  accounts.set(client, id);
}
