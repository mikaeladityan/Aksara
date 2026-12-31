import type { HandleClientError } from "@sveltejs/kit/hooks";
import { z } from "zod";
import { pageErrorText } from "@aksara/web-core/api-error";

// Zod compiles schemas with `new Function`. The CSP forbids that, and each try would send a report.
z.config({ jitless: true });

export const handleError: HandleClientError = ({ kind, error }) => {
  // SvelteKit writes its own errors in English.
  if (kind === "framework") return { message: pageErrorText(error.status) };
  if (kind !== "unknown") return;
  // Report the route and the build here, without the text of the error: it can quote user data (FS11).
  return {
    status: 500,
    code: "client",
    message: "Terjadi kesalahan di halaman ini. Muat ulang halaman.",
  };
};
