import type { components } from "@aksara/api-client";
import { z } from "zod";

type Login = components["schemas"]["LoginRequest"];
type ChangePassword = components["schemas"]["ChangePasswordRequest"];
type Code = Omit<components["schemas"]["VerifyMfaRequest"], "challenge_token">;

export const loginForm = z.object({
  email: z.email("Isi email yang benar, contohnya nama@email.com."),
  password: z.string().min(1, "Isi password.").max(128, "Password maksimal 128 karakter."),
}) satisfies z.ZodType<Login>;

export const codeForm = z.object({
  code: z.string().trim().min(1, "Isi kode.").max(32, "Kode maksimal 32 karakter."),
}) satisfies z.ZodType<Code>;

const passwordSchema = (missingCurrent: string) => {
  const fields = z.object({
    current_password: z.string().min(1, missingCurrent).max(128, "Password maksimal 128 karakter."),
    new_password: z
      .string()
      .min(12, "Minimal 12 karakter.")
      .max(128, "Password maksimal 128 karakter."),
  }) satisfies z.ZodType<ChangePassword>;
  // The repeat is a check of the form only: it never goes to the API.
  return fields
    .extend({ repeat_password: z.string().min(1, "Ulangi password baru.") })
    .refine((form) => form.new_password === form.repeat_password, {
      path: ["repeat_password"],
      message: "Password tidak sama.",
    });
};

/** The setup replaces the temporary password; the account page replaces the current one. */
export const passwordForm = passwordSchema("Isi password sementara.");
export const changePasswordForm = passwordSchema("Isi password sekarang.");

export const endSessionForm = z.object({ id: z.uuid() });
