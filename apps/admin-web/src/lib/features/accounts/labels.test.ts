import { expect, test } from "vitest";
import { accountState } from "./labels.ts";
import { accountCreateTexts, accountTexts } from "./messages.ts";

const account = { status: "active", locked: false, password_reset_required: false } as const;

test.each([
  [{ status: "suspended", locked: true, password_reset_required: true }, "Ditangguhkan"],
  [{ locked: true, password_reset_required: true }, "Terkunci"],
  [{ password_reset_required: true }, "Ganti password"],
  [{}, "Aktif"],
] as const)("the first state that applies to %j", (change, label) => {
  expect(accountState({ ...account, ...change }).label).toBe(label);
});

test("each state has its tone", () => {
  expect(accountState({ ...account, status: "suspended" }).tone).toBe("destructive");
  expect(accountState({ ...account, locked: true }).tone).toBe("warning");
  expect(accountState({ ...account, password_reset_required: true }).tone).toBe("info");
  expect(accountState(account).tone).toBe("success");
});

test("a refusal on an account names the account, and a refusal on a choice does not", () => {
  expect(accountTexts.permission_not_held).toBe("Akun ini memegang izin yang tidak Anda miliki.");
  expect(accountCreateTexts.permission_not_held).toBe("Anda tidak memegang izin ini.");
});
