import adapter from "@sveltejs/adapter-node";
import { sveltekit } from "@sveltejs/kit/vite";
import tailwindcss from "@tailwindcss/vite";
import { playwright } from "@vitest/browser-playwright";
import { defineConfig } from "vitest/config";

export default defineConfig(({ command }) => {
  // SvelteKit validates the variables when it loads the config. A test run and a build need no .env file (FS13).
  // The server reads these two at runtime, so a placeholder never reaches a build output.
  if (process.env.VITEST || command === "build") {
    process.env.API_URL ||= "http://api.test";
    process.env.ADMIN_BFF_SECRET ||= "test-only-bff-secret-not-a-real-one";
  }
  return {
    // The CSP allows fonts of our own origin only (FS08), so no font becomes a data: URL.
    build: {
      assetsInlineLimit: (file: string) =>
        /\.(woff2?|ttf|otf|eot)$/.test(file) ? false : undefined,
    },
    // A dependency that Vite finds during a run reloads the browser test, which then fails.
    optimizeDeps: {
      include: [
        "@lucide/svelte/icons/*",
        "@tanstack/svelte-query",
        "@aksara/ui > bits-ui",
        "@aksara/ui > clsx",
        "svelte-sonner",
        "sveltekit-superforms",
        "sveltekit-superforms/adapters",
        "@aksara/ui > tailwind-merge",
        "@aksara/ui > tailwind-variants",
        "zod",
      ],
    },
    plugins: [
      tailwindcss(),
      sveltekit({
        adapter: adapter(),
        // The browser asks for a new build every minute; +layout.svelte shows the notice.
        version: { pollInterval: 60_000 },
        // FS08. A nonce covers our scripts and styles. Bits UI and the toaster set style attributes.
        csp: {
          mode: "nonce",
          directives: {
            "default-src": ["none"],
            "script-src": ["self"],
            "style-src": ["self"],
            "style-src-attr": ["unsafe-inline"],
            "img-src": ["self", "data:"],
            "font-src": ["self"],
            "connect-src": ["self"],
            "form-action": ["self"],
            "base-uri": ["none"],
            "frame-ancestors": ["none"],
          },
        },
      }),
    ],
    test: {
      projects: [
        {
          extends: true,
          test: {
            name: "server",
            environment: "node",
            include: ["src/**/*.test.ts"],
            exclude: ["src/**/*.browser.test.ts"],
          },
        },
        {
          extends: true,
          test: {
            name: "browser",
            include: ["src/**/*.browser.test.ts"],
            browser: {
              enabled: true,
              provider: playwright(),
              headless: true,
              instances: [{ browser: "chromium" }],
            },
          },
        },
      ],
    },
  };
});
