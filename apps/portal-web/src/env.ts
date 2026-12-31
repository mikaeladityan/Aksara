import { defineEnvVars } from "@sveltejs/kit/env";
import { z } from "zod";
import { GOOGLE_ORIGIN_DEFAULT } from "./lib/google-origin.ts";

// The one list of variables. A missing or wrong one stops the server at the start (FS05, FS13).
export const variables = defineEnvVars({
  API_URL: { schema: z.url() },
  PORTAL_BFF_SECRET: { schema: z.string().min(32) },
  GOOGLE_ORIGIN: { schema: z.url().default(GOOGLE_ORIGIN_DEFAULT) },
});
