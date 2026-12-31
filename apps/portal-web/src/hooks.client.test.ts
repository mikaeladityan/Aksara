import { GENERIC } from "@aksara/web-core/api-error";
import { expect, test } from "vitest";
import { handleError } from "./hooks.client.ts";

test.each([
  [404, "Not Found", "Halaman tidak ditemukan"],
  [400, "Bad Request", GENERIC],
])("a %i of the framework gets no English text", async (status, message, text) => {
  const answer = await handleError({
    kind: "framework",
    error: { status, message },
    event: {},
  } as never); // reason: the hook reads no event
  expect(answer).toEqual({ message: text });
});
