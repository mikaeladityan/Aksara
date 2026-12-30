import { expect, test } from "vitest";
import { LEVELS, PERMISSION_MODULES, PERMISSIONS } from "./permission-labels.ts";

test("the permission dialog has its texts", () => {
  expect(PERMISSION_MODULES.admin_accounts).toEqual({
    label: "Akun admin",
    line: "Akun tim internal, statusnya, dan keamanannya",
    group: "Platform",
  });
  expect(PERMISSION_MODULES.admin_org).toEqual({
    label: "Organisasi",
    line: "Divisi, Posisi, Jabatan, dan hak aksesnya",
    group: "Platform",
  });
  expect(Object.values(PERMISSIONS).map((permission) => permission.name)).toEqual([
    "Lihat akun",
    "Kelola akun",
    "Lihat organisasi",
    "Kelola organisasi",
  ]);
  expect(PERMISSIONS["admin_org:write"].line).toBe(
    "Susun Divisi dan Posisi, buat atau hapus Jabatan, atur hak akses.",
  );
  expect(LEVELS).toEqual({ none: "Tidak ada", read: "Lihat", full: "Penuh", custom: "Kustom" });
});
