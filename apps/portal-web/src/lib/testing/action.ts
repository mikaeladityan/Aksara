// Runs a form action or a load of a public page against a fake API.
import { createApi } from "#lib/server/api.ts";
import { cookieJar, fakeEvent, outcome } from "./fake.ts";

export function publicEvent({
  url,
  form,
  actor = null,
  cookies = cookieJar(),
  tenants = null,
}: {
  url: string;
  form?: Record<string, string>;
  actor?: object | null;
  cookies?: ReturnType<typeof cookieJar>;
  tenants?: object | null;
}) {
  return fakeEvent({
    url: `http://localhost${url}`,
    cookies,
    form,
    locals: {
      api: createApi({ requestId: "r1", clientIp: () => "10.0.0.9", userAgent: null }),
      actor: async () => actor,
      tenants: async () => tenants,
      requestId: "r1",
    },
  });
}

/** The data of the form that goes back to the browser, from a success or a failure. */
export async function formResult(run: unknown) {
  const { result } = await outcome(run as Promise<unknown>); // reason: an action's own result type
  if (!result || typeof result !== "object") throw new Error("not a form result");
  const answer = result as { status?: number; data?: { form: unknown }; form?: unknown };
  return {
    status: answer.status ?? 200,
    form: (answer.data?.form ?? answer.form) as {
      data: Record<string, string>;
      errors: Record<string, string[] | undefined>;
      message?: { type: string; text: string; code?: string };
    },
  };
}
