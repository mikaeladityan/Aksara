import { ApiError } from "@aksara/web-core/api-error";
import { formatRelativeMinutes } from "@aksara/web-core/format";
import { TENANT_GONE as GONE } from "./tenant-gone.ts";

/** A limit of one day can be far away: from 60 minutes on, whole hours, rounded up. */
function waitText(seconds: number): string {
  const minutes = Math.ceil(seconds / 60);
  return minutes < 60 ? formatRelativeMinutes(seconds) : `${Math.ceil(minutes / 60)} jam`;
}

/** The texts of the codes of the Lembaga routes, by API code (ui.md → Messages). */
export function tenantTexts(cause: unknown): Record<string, string> {
  const wait = cause instanceof ApiError ? cause.retryAfterSeconds : undefined;
  return {
    owner_limit: "Satu akun bisa menjadi Pemilik di paling banyak 3 Lembaga.",
    last_owner:
      "Lembaga harus punya minimal satu Pemilik. Beri peran Pemilik ke anggota lain dulu.",
    already_member: "Email ini sudah menjadi anggota.",
    already_invited: "Email ini sudah punya undangan. Kirim ulang dari tab Undangan.",
    invitation_limit: `Batas 20 undangan per hari tercapai. Coba lagi ${
      wait === undefined ? "nanti" : `dalam ${waitText(wait)}`
    }.`,
    invitation_ended: "Undangan ini sudah tidak berlaku. Minta undangan baru ke pengundang.",
    tenant_changed: "Anda sudah berpindah Lembaga di tab lain. Muat ulang halaman ini.",
    not_a_member: GONE,
    no_active_tenant: GONE,
  };
}
