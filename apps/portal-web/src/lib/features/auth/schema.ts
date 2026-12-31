import type { components } from "@aksara/api-client";
import { z } from "zod";

type Body<Name extends keyof components["schemas"]> = components["schemas"][Name];

const email = z
  .string()
  .trim()
  .pipe(
    z
      .email("Isi email yang benar, contohnya nama@email.com.")
      .max(254, "Email maksimal 254 karakter."),
  );
const name = z.string().trim().min(1, "Isi nama.").max(120, "Nama maksimal 120 karakter.");
const newPassword = z
  .string()
  .min(12, "Minimal 12 karakter.")
  .max(128, "Password maksimal 128 karakter.");

export const loginForm = z.object({
  email: z.email("Isi email yang benar, contohnya nama@email.com."),
  password: z.string().min(1, "Isi password.").max(128, "Password maksimal 128 karakter."),
}) satisfies z.ZodType<Body<"PortalLoginRequest">>;

export const linkForm = z.object({
  password: z.string().min(1, "Isi password.").max(128, "Password maksimal 128 karakter."),
}) satisfies z.ZodType<Omit<Body<"PortalGoogleLinkRequest">, "challenge_token">>;

const changePasswordFields = z.object({
  current_password: z
    .string()
    .min(1, "Isi password sekarang.")
    .max(128, "Password maksimal 128 karakter."),
  new_password: newPassword,
}) satisfies z.ZodType<Body<"PortalChangePasswordRequest">>;
// The repeat is a check of the form only: it never goes to the API.
export const changePasswordForm = changePasswordFields
  .extend({ repeat_password: z.string().min(1, "Ulangi password baru.") })
  .refine((form) => form.new_password === form.repeat_password, {
    path: ["repeat_password"],
    message: "Password tidak sama.",
  });

export const endSessionForm = z.object({ id: z.uuid() });

export const registerForm = z.object({ name, email }) satisfies z.ZodType<
  Body<"PortalRegistrationRequest">
>;

export const forgotForm = z.object({ email }) satisfies z.ZodType<
  Body<"PortalPasswordResetRequest">
>;

// The repeat is a check of the form only: it never goes to the API. The token comes from the URL.
const sameRepeat = <T extends { password: string; repeat_password: string }>(form: T) =>
  form.password === form.repeat_password;
const mismatch = { path: ["repeat_password"], message: "Password tidak sama." };
const passwords = {
  password: newPassword,
  repeat_password: z.string().min(1, "Ulangi password."),
};

const confirmFields = z.object({ name, ...passwords }) satisfies z.ZodType<
  Omit<Body<"PortalRegistrationConfirmRequest">, "token">
>;
export const confirmForm = confirmFields.refine(sameRepeat, mismatch);

const resetFields = z.object(passwords) satisfies z.ZodType<
  Omit<Body<"PortalPasswordResetConfirmRequest">, "token">
>;
export const resetForm = resetFields.refine(sameRepeat, mismatch);

/** The `reason` values of ui.md. Any other value is dropped. */
export const noticeReason = z
  .enum([
    "ended",
    "confirmed",
    "reset",
    "google_cancelled",
    "google_failed",
    "google_unverified",
    "google_other",
    "link_expired",
  ])
  .optional()
  .catch(undefined);
export type NoticeReason = NonNullable<z.infer<typeof noticeReason>>;

/** The `reason` of /register (ui.md). Any other value is dropped. */
export const registerReason = z.enum(["google_confirm"]).optional().catch(undefined);
export type RegisterReason = NonNullable<z.infer<typeof registerReason>>;
