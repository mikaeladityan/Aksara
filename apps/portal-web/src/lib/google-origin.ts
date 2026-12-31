// The one default of the `GOOGLE_ORIGIN` setting. The CSP (vite.config.ts) and the start of the Google
// sign-in (src/env.ts) read the same setting. The UAT run points it at the local fake.
export const GOOGLE_ORIGIN_DEFAULT = "https://accounts.google.com";
