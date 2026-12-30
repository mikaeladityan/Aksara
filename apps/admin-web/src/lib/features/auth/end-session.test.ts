import { describe, expect, test, vi } from "vitest";
import { endSessionSubmit } from "./end-session.ts";

function submit({ target = "session-2" as string | undefined, free = true } = {}) {
  const calls = {
    onEnded: vi.fn(),
    onFailed: vi.fn(),
    onChanged: vi.fn(),
    cancel: vi.fn(),
    update: vi.fn(async () => {}),
  };
  const formData = new FormData();
  const done = endSessionSubmit({ target: () => target, start: () => free, ...calls })({
    formData,
    cancel: calls.cancel,
  } as never); // reason: the parts that the function reads
  const answer = async (result: object) => {
    const handle = await done;
    await handle?.({ result, update: calls.update } as never); // reason: the parts it reads
  };
  return { calls, formData, answer };
}

describe("endSessionSubmit", () => {
  test("sends the id of the asked session", () => {
    const { formData, calls } = submit();
    expect(formData.get("id")).toBe("session-2");
    expect(calls.cancel).not.toHaveBeenCalled();
  });

  test.each([{ target: "" }, { free: false }])("%o cancels the post", (state) => {
    const { calls } = submit({ target: "session-2", ...state });
    expect(calls.cancel).toHaveBeenCalledOnce();
  });

  test("a success ends the question", async () => {
    const { calls, answer } = submit();
    await answer({ type: "success", data: { ended: true } });
    expect(calls.onEnded).toHaveBeenCalledOnce();
    expect(calls.onFailed).not.toHaveBeenCalled();
  });

  test.each([
    [{ endError: "Layanan sedang terganggu." }, "Layanan sedang terganggu."],
    [{}, "Terjadi kesalahan di server. Coba lagi."],
  ])("a failure %o shows its text", async (data, text) => {
    const { calls, answer } = submit();
    await answer({ type: "failure", data });
    expect(calls.onFailed).toHaveBeenCalledWith(text);
    expect(calls.onEnded).not.toHaveBeenCalled();
  });

  test("a thrown error shows its text and reads the list again", async () => {
    const { calls, answer } = submit();
    await answer({ type: "error", error: { message: "Sesi Anda sudah berakhir. Masuk lagi." } });
    expect(calls.onFailed).toHaveBeenCalledWith("Sesi Anda sudah berakhir. Masuk lagi.");
    expect(calls.onChanged).toHaveBeenCalledOnce();
    expect(calls.onEnded).not.toHaveBeenCalled();
  });
});
