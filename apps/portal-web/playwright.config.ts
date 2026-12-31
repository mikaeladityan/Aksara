// The UAT run of the Portal (docs/testing/browser-ui.md). It writes to the database of the running API.
//
// The run needs, all on one `_uat_` database: the API with GOOGLE_ISSUER at the fake Google, the worker with
// WORKER_RUN_SCHEDULES=true (it sends the mails), `uat_google`, Mailpit, and the built web app with
//   ORIGIN=<E2E_BASE_URL> GOOGLE_ORIGIN=<fake Google, also at build time>
//   ADDRESS_HEADER=x-forwarded-for XFF_DEPTH=1    (each test names its own address, BR22)
// The API builds the mail links from PORTAL_ORIGIN, so it is E2E_BASE_URL too.
import { fileURLToPath } from "node:url";
import { defineConfig, devices } from "@playwright/test";

const topic = process.env.UAT_TOPIC ?? "";
if (process.env.UAT !== "1" || !/^[a-z0-9]+(-[a-z0-9]+)*$/.test(topic)) {
  throw new Error("This run needs UAT=1 and a kebab-case UAT_TOPIC: it writes to a UAT database.");
}
// Traces hold typed values, so everything stays below .uat/ (ADR 0009).
const out = fileURLToPath(new URL(`../../.uat/${topic}/portal-web/`, import.meta.url));

export default defineConfig({
  testDir: "./e2e",
  globalSetup: "./e2e/global-setup.ts",
  outputDir: `${out}results`,
  reporter: [["list"], ["json", { outputFile: `${out}results.json` }]],
  workers: 2,
  fullyParallel: true,
  retries: 0,
  // A test can wait for several mails, and the outbox leaves every 5 seconds.
  timeout: 180_000,
  expect: { timeout: 10_000 },
  use: {
    baseURL: process.env.E2E_BASE_URL ?? "http://localhost:5185",
    locale: "id-ID",
    // A locator that never matches fails here, not at the timeout of the test.
    actionTimeout: 20_000,
    video: "on",
    trace: "on",
    screenshot: "on",
  },
  // Desktop only: the team tests tablet and phone by hand.
  projects: [
    {
      name: "desktop",
      use: { ...devices["Desktop Chrome"], viewport: { width: 1280, height: 800 } },
    },
  ],
});
