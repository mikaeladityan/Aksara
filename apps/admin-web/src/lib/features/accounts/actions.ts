// What a person can do on an account, and how the dialog asks for it. UX only: the API decides (FS01).
import { can, type Grants } from "@aksara/api-client";

type Account = {
  id: string;
  status: "active" | "suspended";
  locked: boolean;
  mfa_enrolled: boolean;
  live_session_count: number;
  all_permissions: boolean;
};

/** `own` and `protected` show a text instead of the actions. `read` shows neither. */
export type Access = "actions" | "own" | "protected" | "read";

export function access(
  actor: Grants & { id: string },
  account: Account,
  superAdmin: boolean,
): Access {
  if (!can(actor, "PATCH /admin/accounts/{id}")) return "read";
  if (account.id === actor.id) return "own";
  if (account.all_permissions && !superAdmin) return "protected";
  return "actions";
}

export type ActionName =
  "move" | "suspend" | "reactivate" | "unlock" | "resetPassword" | "resetMfa" | "endSessions";

/** In the order of the menu. The status change is last, after a separator. */
export function menuActions(account: Account): ActionName[] {
  const offered: [ActionName, boolean][] = [
    ["move", true],
    ["unlock", account.locked],
    ["resetPassword", true],
    ["resetMfa", account.mfa_enrolled],
    ["endSessions", account.live_session_count > 0],
    ["suspend", account.status === "active"],
    ["reactivate", account.status === "suspended"],
  ];
  return offered.flatMap(([name, applies]) => (applies ? [name] : []));
}

type Action = {
  label: string;
  title: (name: string) => string;
  consequence: string;
  variant: "destructive" | "warning" | "default";
};

export const ACTIONS: Record<ActionName, Action> = {
  move: {
    label: "Pindah Jabatan",
    title: (name) => `Pindah Jabatan akun ${name}?`,
    consequence: "Izinnya berubah pada permintaan berikutnya.",
    variant: "default",
  },
  suspend: {
    label: "Tangguhkan",
    title: (name) => `Tangguhkan akun ${name}?`,
    consequence: "Semua sesinya berakhir dan akun tidak bisa masuk sampai diaktifkan kembali.",
    variant: "destructive",
  },
  reactivate: {
    label: "Aktifkan kembali",
    title: (name) => `Aktifkan kembali akun ${name}?`,
    consequence: "Akun bisa masuk lagi.",
    variant: "default",
  },
  unlock: {
    label: "Buka kunci",
    title: (name) => `Buka kunci akun ${name}?`,
    consequence: "Akun bisa langsung mencoba masuk lagi.",
    variant: "default",
  },
  resetPassword: {
    label: "Reset password",
    title: (name) => `Reset password akun ${name}?`,
    consequence: "Semua sesinya berakhir. Pemilik akun wajib mengganti password saat masuk.",
    variant: "warning",
  },
  resetMfa: {
    label: "Reset MFA",
    title: (name) => `Reset MFA akun ${name}?`,
    consequence: "Semua sesinya berakhir. Pemilik akun mendaftarkan autentikator lagi saat masuk.",
    variant: "warning",
  },
  endSessions: {
    label: "Akhiri semua sesi",
    title: (name) => `Akhiri semua sesi akun ${name}?`,
    consequence: "Pemilik akun harus masuk lagi di semua perangkat.",
    variant: "warning",
  },
};
