import { defineEnvVars } from "@sveltejs/kit/env";
import { z } from "zod";

// The one list of variables. A missing or wrong one stops the server at the start (FS05).
// Server code imports them from `$app/env/private`. `public: true` would send one to the browser.
export const variables = defineEnvVars({
  API_URL: { schema: z.url() },
  ADMIN_BFF_SECRET: { schema: z.string().min(32) },
});
