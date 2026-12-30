import { describe, expect, test } from "vitest";
import { ApiError, GENERIC, unwrap, unwrapEmpty } from "./api-error.ts";

const response = (status: number, headers: Record<string, string> = {}) =>
  new Response(null, { status, headers });

function thrown(run: () => unknown): ApiError {
  try {
    run();
  } catch (error) {
    if (error instanceof ApiError) return error;
    throw error;
  }
  throw new Error("nothing was thrown");
}
const failure = (status: number, error: unknown, headers?: Record<string, string>) =>
  thrown(() => unwrap({ error, response: response(status, headers) }));

describe("unwrap", () => {
  test("returns the data of a success", () => {
    expect(unwrap({ data: { id: 1 }, response: response(200) })).toEqual({ id: 1 });
  });

  test("keeps the status, the code, and the field details", () => {
    const details = [{ path: "new_password", code: "password_too_common", message: "too common" }];
    const error = failure(422, { code: "validation_failed", details });
    expect([error.status, error.code, error.details]).toEqual([422, "validation_failed", details]);
    expect(error.message).toBe("Periksa isian Anda.");
  });

  test.each([null, "text", 7, [], { code: 5, details: "x" }])(
    "does not trust the body %j",
    (body) => {
      const error = failure(400, body);
      expect([error.code, error.details, error.message]).toEqual([
        "unknown",
        [],
        "Permintaan ditolak.",
      ]);
    },
  );

  test("drops a detail without a path and a message", () => {
    const good = { path: "name", code: "length", message: "required" };
    const error = failure(422, {
      code: "validation_failed",
      details: [null, { path: 1, message: "x" }, good],
    });
    expect(error.details).toEqual([good]);
  });

  test("gives a detail without a code an empty one", () => {
    const error = failure(422, {
      code: "validation_failed",
      details: [{ path: "name", message: "required" }],
    });
    expect(error.details).toEqual([{ path: "name", code: "", message: "required" }]);
  });

  test.each([
    ["unauthorized", 401, "Sesi Anda sudah berakhir. Masuk lagi."],
    ["forbidden", 403, "Anda tidak punya izin untuk tindakan ini."],
    ["not_found", 404, "Data tidak ditemukan."],
    ["stale_version", 409, "Data ini sudah berubah. Muat ulang untuk melihat yang terbaru."],
    ["rate_limited", 429, "Terlalu banyak percobaan. Coba lagi nanti."],
    ["service_unavailable", 503, "Layanan sedang terganggu. Coba lagi sebentar lagi."],
    ["timeout", 504, "Hasilnya belum pasti. Periksa datanya sebelum mencoba lagi."],
  ])("gives %s its own text", (code, status, text) => {
    expect(failure(status, { code }).message).toBe(text);
  });

  test("shows no other 5xx code and no text of the API", () => {
    expect(failure(500, { code: "forbidden", message: "relation x" }).message).toBe(GENERIC);
    expect(failure(500, { code: "internal" }).message).toBe(GENERIC);
  });

  test("does not take a text from the prototype", () => {
    expect(failure(400, { code: "toString" }).message).toBe("Permintaan ditolak.");
  });

  test.each([
    [429, "90", 90],
    [429, "0", undefined],
    [429, "-1", undefined],
    [429, "1.5", undefined],
    [429, "Wed, 30 Dec 2026 10:00:00 GMT", undefined],
    [503, "90", undefined],
  ])("status %i with retry-after %j waits %s", (status, header, expected) => {
    const error = failure(status, {}, { "retry-after": header });
    expect(error.retryAfterSeconds).toBe(expected);
  });

  test("a 204 has no data, so it is an error here", () => {
    expect(thrown(() => unwrap({ response: response(204) })).status).toBe(204);
  });
});

describe("unwrapEmpty", () => {
  test("accepts a 204", () => {
    expect(() => unwrapEmpty({ response: response(204) })).not.toThrow();
  });

  test("throws the error of the API", () => {
    const run = () => unwrapEmpty({ error: { code: "not_found" }, response: response(404) });
    expect(thrown(run).code).toBe("not_found");
  });
});
