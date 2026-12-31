import type { sveltekit } from "@sveltejs/kit/vite";

// FS08. A nonce covers our scripts and styles. Bits UI and the toaster set style attributes.
// Read by vite.config.ts at build time; a test reads it too.
export const cspFor = (googleOrigin: string) =>
  ({
    mode: "nonce",
    directives: {
      "default-src": ["none"],
      "script-src": ["self"],
      "style-src": ["self"],
      "style-src-attr": ["unsafe-inline"],
      "img-src": ["self", "data:"],
      "font-src": ["self"],
      "connect-src": ["self"],
      // Chromium also checks the redirect that answers a form: the Google sign-in leaves the site (N4).
      // reason: `URL` gives a valid origin, which the CSP type cannot see in a `string`.
      "form-action": ["self", new URL(googleOrigin).origin as `https://${string}.${string}`],
      "base-uri": ["none"],
      "frame-ancestors": ["none"],
    },
  }) satisfies NonNullable<Parameters<typeof sveltekit>[0]>["csp"];
