// Test doubles for component tests. Only the network is fake (FQ03).
import { QueryClient } from "@tanstack/svelte-query";
import type { Component } from "svelte";
import { vi } from "vitest";
import { render } from "vitest-browser-svelte";
import QueryFixture from "./query-fixture.svelte";

export type Call = { url: string; method: string; body: string };
type Answer = { status?: number; body?: unknown };

/** Answers each request by the handler, and records it. */
export function stubFetch(handler: (call: Call) => Answer | Promise<Answer>) {
  const calls: Call[] = [];
  vi.stubGlobal("fetch", async (input: string | URL, init: RequestInit = {}) => {
    const { pathname, search } = new URL(String(input), location.origin);
    const call = {
      url: pathname + search,
      method: init.method ?? "GET",
      body: String(init.body ?? ""),
    };
    calls.push(call);
    const { status = 200, body } = await handler(call);
    return new Response(JSON.stringify(body ?? null), {
      status,
      headers: { "content-type": "application/json" },
    });
  });
  return calls;
}

/**
 * A network that answers by path: the first key that the path starts with. A function gives its own status.
 * A path without a key never answers.
 */
export function network(answers: Record<string, unknown>) {
  return stubFetch(({ url }) => {
    const path = Object.keys(answers).find((key) => url.startsWith(key));
    if (path === undefined) return new Promise<never>(() => {});
    const answer = answers[path];
    return typeof answer === "function" ? (answer as () => Answer)() : { body: answer };
  });
}

/** Every id of the page that is used twice. A second use of one id breaks a label (BR22). */
export function duplicateIds() {
  const ids = [...document.querySelectorAll("[id]")].map((node) => node.id);
  return ids.filter((id, index) => ids.indexOf(id) !== index);
}

export async function renderWithQuery(component: Component<never>, props: object) {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  const onRefresh = vi.fn();
  const screen = await render(QueryFixture, {
    // Under `props`: `component` is also the name of a render option.
    props: {
      client,
      onRefresh,
      // reason: the fixture takes any component; each test gives the props of its own
      component: component as unknown as Component<Record<string, unknown>>,
      props: props as Record<string, unknown>,
    },
  });
  return { screen, client, onRefresh };
}
