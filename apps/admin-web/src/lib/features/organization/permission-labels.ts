// The texts of the permission dialog. The one place that names a key by hand (FS12).
import type { components } from "@aksara/api-client";

// The contract enum also holds the Portal keys. An Admin Role never holds one (S20).
type Permission = Extract<components["schemas"]["Permission"], `admin_${string}`>;
type Module = Permission extends `${infer M}:${string}` ? M : never;

/** The modules of the permission dialog. A new key without a text fails the check. */
export const PERMISSION_MODULES = {
  admin_accounts: {
    label: "Akun admin",
    line: "Akun tim internal, statusnya, dan keamanannya",
    group: "Platform",
  },
  admin_org: {
    label: "Organisasi",
    line: "Divisi, Posisi, Jabatan, dan hak aksesnya",
    group: "Platform",
  },
} satisfies Record<Module, { label: string; line: string; group: string }>;

export const PERMISSIONS = {
  "admin_accounts:read": {
    name: "Lihat akun",
    line: "Daftar dan detail akun: jabatan, status, kunci, login terakhir, sesi aktif.",
  },
  "admin_accounts:write": {
    name: "Kelola akun",
    line: "Tambah, ubah, pindah jabatan, tangguhkan, buka kunci, reset password dan MFA, akhiri sesi.",
  },
  "admin_org:read": {
    name: "Lihat organisasi",
    line: "Bagan, urutan Posisi, dan hak akses tiap Jabatan.",
  },
  "admin_org:write": {
    name: "Kelola organisasi",
    line: "Susun Divisi dan Posisi, buat atau hapus Jabatan, atur hak akses.",
  },
} satisfies Record<Permission, { name: string; line: string }>;

/** The quick levels of a module. "Kustom" is a mix that no level names. */
export const LEVELS = { none: "Tidak ada", read: "Lihat", full: "Penuh", custom: "Kustom" };

/** A save that drops the own key to this page asks once more. */
export const MANAGE_ORG: Permission = "admin_org:write";
