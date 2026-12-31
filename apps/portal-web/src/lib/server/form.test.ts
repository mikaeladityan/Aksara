import { ApiError, GENERIC } from "@aksara/web-core/api-error";
import { redirect } from "@sveltejs/kit";
import { superValidate } from "sveltekit-superforms";
import { zod4 } from "sveltekit-superforms/adapters";
import { afterEach, describe, expect, test, vi } from "vitest";
import { z } from "zod";
import { failForm, type FormMessage } from "./form.ts";

const schema = z.object({ code: z.string(), name: z.string() });
const form = () => superValidate<z.infer<typeof schema>, FormMessage>(zod4(schema));
const text = { invalid_code: "Kode salah.", conflict: "Bentrok." };
const detail = (path: string, code: string) => ({ path, code, message: "the English message" });

afterEach(() => vi.restoreAllMocks());

/** `message` types its answer as a failure or a success. Every answer here is a failure. */
function failed(...args: Parameters<typeof failForm<z.infer<typeof schema>>>) {
  const result = failForm(...args);
  if (!("status" in result)) throw new Error("not a failure");
  return result;
}

describe("failForm", () => {
  test("puts the text of a known detail code on its field", async () => {
    const cause = new ApiError(422, "validation_failed", [detail("code", "invalid_code")]);
    const result = failed(await form(), cause, "r1", { text });
    expect(result.status).toBe(422);
    expect(result.data.form.errors).toEqual({ code: ["Kode salah."] });
  });

  test("shows its own text for an unknown detail code, never the English one", async () => {
    const cause = new ApiError(422, "validation_failed", [detail("name", "length")]);
    const result = failed(await form(), cause, "r1", { text });
    expect(result.data.form.errors).toEqual({ name: ["Isian ini belum benar."] });
    expect(JSON.stringify(result.data)).not.toContain("English");
  });

  test("does not take a text from the prototype", async () => {
    const cause = new ApiError(422, "validation_failed", [detail("name", "toString")]);
    const result = failed(await form(), cause, "r1", { text });
    expect(result.data.form.errors).toEqual({ name: ["Isian ini belum benar."] });
  });

  test("a detail without a field of the form is a form message", async () => {
    const cause = new ApiError(422, "validation_failed", [detail("other", "invalid_code")]);
    const result = failed(await form(), cause, "r1", { text });
    expect(result.data.form.message).toEqual({
      type: "error",
      text: "Periksa isian Anda.",
      code: "validation_failed",
    });
  });

  test("maps the body code to its text", async () => {
    const result = failed(await form(), new ApiError(409, "conflict"), "r1", { text });
    expect([result.status, result.data.form.message?.text]).toEqual([409, "Bentrok."]);
  });

  test("puts the text of a mapped body code on its field", async () => {
    const result = failed(await form(), new ApiError(409, "conflict"), "r1", {
      text,
      field: { conflict: "name" },
    });
    expect([result.status, result.data.form.errors]).toEqual([409, { name: ["Bentrok."] }]);
    expect(result.data.form.message).toBeUndefined();
  });

  test("a mapped body code without a text keeps the message of the answer", async () => {
    const result = failed(await form(), new ApiError(403, "forbidden"), "r1", {
      field: { forbidden: "name" },
    });
    expect(result.data.form.errors).toEqual({
      name: ["Anda tidak punya izin untuk tindakan ini."],
    });
  });

  test("a mapped field that the form does not hold is a form message", async () => {
    const result = failed(await form(), new ApiError(409, "conflict"), "r1", {
      text,
      field: { conflict: "other" },
    });
    expect([result.status, result.data.form.message?.text]).toEqual([409, "Bentrok."]);
  });

  test("does not take a field from the prototype", async () => {
    const result = failed(await form(), new ApiError(409, "toString"), "r1", { field: {} });
    expect(result.data.form.message?.code).toBe("toString");
  });

  test("a 401 ends the session", async () => {
    const current = await form();
    const cause = new ApiError(401, "unauthorized");
    expect(() => failForm(current, cause, "r1")).toThrow(cause);
  });

  test("a 401 is a form message with keep401", async () => {
    const result = failed(await form(), new ApiError(401, "invalid_code"), "r1", {
      text,
      keep401: true,
    });
    expect([result.status, result.data.form.message?.text]).toEqual([401, "Kode salah."]);
  });

  test("an unexpected error is logged and shows the generic text", async () => {
    const log = vi.spyOn(console, "error").mockImplementation(() => {});
    const result = failed(await form(), new Error("boom"), "r1");
    expect([result.status, result.data.form.message?.text]).toEqual([500, GENERIC]);
    expect(log).toHaveBeenCalledTimes(1);
  });

  test("a redirect passes", async () => {
    const current = await form();
    let thrown: unknown;
    try {
      redirect(303, "/x");
    } catch (cause) {
      thrown = cause;
    }
    expect(() => failForm(current, thrown, "r1")).toThrow();
  });
});
