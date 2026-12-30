import { expect, test } from "vitest";
import { jabatanName } from "./labels.ts";

test("a Jabatan reads Divisi and Posisi", () => {
  expect(jabatanName("Operasional", "Manager")).toBe("Operasional · Manager");
});
