// The UAT run of the admin web (docs/testing/browser-ui.md). It writes to the database of the running API.
import { fileURLToPath } from "node:url";
import { defineConfig, devices } from "@playwright/test";

const topic = process.env.UAT_TOPIC ?? "";
if (process.env.UAT !== "1" || !/^[a-z0-9]+(-[a-z0-9]+)*$/.test(topic)) {
  throw new Error("This run needs UAT=1 and a kebab-case UAT_TOPIC: it writes to a UAT database.");
}
// Traces hold typed values, so everything stays below .uat/ (ADR 0009).
const out = fileURLToPath(new URL(`../../.uat/${topic}/admin-web/`, import.meta.url));

export default defineConfig({
  testDir: "./e2e",
  globalSetup: "./e2e/global-setup.ts",
  outputDir: `${out}results`,
  reporter: [["list"], ["json", { outputFile: `${out}results.json` }]],
  workers: 4,
  fullyParallel: true,
  retries: 0,
  // A TOTP code works once, so a test can wait for the next step of 30 seconds more than once.
  timeout: 180_000,
  use: {
    baseURL: process.env.E2E_BASE_URL ?? "http://localhost:5184",
    locale: "id-ID",
    // A locator that never matches fails here, not at the timeout of the test.
    actionTimeout: 20_000,
    video: "on",
    trace: "on",
    screenshot: "on",
  },
  projects: [
    {
      name: "desktop",
      use: { ...devices["Desktop Chrome"], viewport: { width: 1280, height: 800 } },
    },
    { name: "phone", use: { viewport: { width: 390, height: 844 } } },
  ],
});
