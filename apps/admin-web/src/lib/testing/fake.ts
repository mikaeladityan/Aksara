// Test doubles for server tests. Only the network and the cookie jar are fake (FQ03).
import { type Cookies, isRedirect, type RequestEvent } from "@sveltejs/kit";
import { vi } from "vitest";

export type CookieCall = { name: string; value: string; options: Record<string, unknown> };

/** A cookie jar that records each write. */
export function cookieJar(initial: Record<string, string> = {}) {
  const values = new Map(Object.entries(initial));
  const written: CookieCall[] = [];
  const deleted: { name: string; options: Record<string, unknown> }[] = [];
  const jar = {
    written,
    deleted,
    get: (name: string) => values.get(name),
    set: (name: string, value: string, options: Record<string, unknown>) => {
      values.set(name, value);
      written.push({ name, value, options });
    },
    delete: (name: string, options: Record<string, unknown>) => {
      values.delete(name);
      deleted.push({ name, options });
    },
  };
  return jar as unknown as Cookies & typeof jar; // reason: a test double of the parts in use
}
export type CookieJar = ReturnType<typeof cookieJar>;

export type Answer = { status: number; body?: unknown; headers?: Record<string, string> };

/** Replaces the global fetch. The answers are used in order; the last one repeats. */
export function fakeFetch(...answers: Answer[]) {
  const requests: Request[] = [];
  const fetch = vi.fn(async (input: Request) => {
    requests.push(input.clone());
    const answer = answers[Math.min(requests.length, answers.length) - 1] ?? { status: 500 };
    return new Response(answer.body === undefined ? null : JSON.stringify(answer.body), {
      status: answer.status,
      headers: { "content-type": "application/json", ...answer.headers },
    });
  });
  vi.stubGlobal("fetch", fetch);
  return { requests, fetch };
}

export function fakeEvent({
  url = "http://localhost/",
  cookies = cookieJar(),
  headers = {},
  form,
  body,
  locals = {},
}: {
  url?: string;
  cookies?: CookieJar;
  headers?: Record<string, string>;
  form?: Record<string, string>;
  /** A raw POST body, for a /bff/* handler. */
  body?: string;
  locals?: object;
} = {}): RequestEvent {
  const sent = form ? new URLSearchParams(form) : body;
  const request =
    sent === undefined
      ? new Request(url, { headers })
      : new Request(url, { method: "POST", headers, body: sent });
  const event = {
    cookies,
    request,
    url: new URL(url),
    route: { id: "/test" },
    locals,
    getClientAddress: () => "10.0.0.9",
  };
  return event as unknown as RequestEvent; // reason: a test double of the parts in use
}

export const actorBody = {
  id: "0197b1c2-0000-7000-8000-000000000000",
  name: "Budi",
  email: "budi@example.test",
  division: { id: "0197b1c2-0000-7000-8000-000000000001", name: "Ops" },
  position: { id: "0197b1c2-0000-7000-8000-000000000002", name: "Admin" },
  role: { id: "0197b1c2-0000-7000-8000-000000000003" },
  all_permissions: false,
  mfa_enrolled: true,
  password_reset_required: false,
  permissions: [],
  references: [],
};

/** The redirect or the result of an action or a load. */
export async function outcome<T>(run: T | Promise<T>) {
  try {
    return { result: await run };
  } catch (cause) {
    if (isRedirect(cause)) return { status: cause.status, location: cause.location };
    throw cause;
  }
}
