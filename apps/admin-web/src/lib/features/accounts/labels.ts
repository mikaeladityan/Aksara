import type { components } from "@aksara/api-client";
import type { StatusTone } from "@aksara/ui/status-badge";

type AccountState =
  components["schemas"]["AdminAccountState"] | "locked" | "password_reset_required";

export const ACCOUNT_STATES = {
  active: { label: "Aktif", tone: "success" },
  suspended: { label: "Ditangguhkan", tone: "destructive" },
  locked: { label: "Terkunci", tone: "warning" },
  password_reset_required: { label: "Ganti password", tone: "info" },
} satisfies Record<AccountState, { label: string; tone: StatusTone }>;

type Flags = {
  status: components["schemas"]["AdminAccountState"];
  locked: boolean;
  password_reset_required: boolean;
};

/** The one badge of an account: the first that applies. */
export function accountState({ status, locked, password_reset_required }: Flags) {
  if (status === "suspended") return ACCOUNT_STATES.suspended;
  if (locked) return ACCOUNT_STATES.locked;
  if (password_reset_required) return ACCOUNT_STATES.password_reset_required;
  return ACCOUNT_STATES[status];
}
