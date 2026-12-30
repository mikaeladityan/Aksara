import { svelte } from "@sveltejs/vite-plugin-svelte";
import tailwindcss from "@tailwindcss/vite";
import { playwright } from "@vitest/browser-playwright";
import { defineConfig } from "vitest/config";

export default defineConfig({
  plugins: [tailwindcss(), svelte({ configFile: false })],
  // A dependency that Vite finds during a run reloads the browser test, which then fails.
  optimizeDeps: {
    include: [
      "@lucide/svelte/icons/*",
      "@tanstack/svelte-table",
      "bits-ui",
      "clsx",
      "svelte-sonner",
      "tailwind-merge",
      "tailwind-variants",
    ],
  },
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
});
