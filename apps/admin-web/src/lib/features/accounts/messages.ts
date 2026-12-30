import { organizationTexts } from "#lib/features/organization/messages.ts";

/** For a new account: a refusal there is about the chosen Role. */
export const accountCreateTexts: Record<string, string> = {
  ...organizationTexts,
  own_account: "Ini akun Anda sendiri. Ubah lewat Akun saya.",
  email_taken: "Email ini sudah dipakai akun lain.",
};

/** For an action on an existing account: a refusal there is about its keys (BR8). */
export const accountTexts: Record<string, string> = {
  ...accountCreateTexts,
  permission_not_held: "Akun ini memegang izin yang tidak Anda miliki.",
};
