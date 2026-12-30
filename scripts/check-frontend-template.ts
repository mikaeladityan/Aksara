#!/usr/bin/env bun
// Proves that the frontend example works: types, tests, build, repo greps, and a run in a real Chromium.
// Run it after a change of the example or of a frontend library version: bun run check:template
//   --no-browser  skips the Chromium run (a machine without Chromium)
import { cpSync, mkdirSync, readdirSync, rmSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";

const source = join(import.meta.dir, "../.agents/skills/frontend-dev-flow/templates/app");
// Not under /tmp: svelte-check cannot read a path behind a symlink, and /tmp is one on macOS.
const root = join(process.env.XDG_CACHE_HOME ?? join(homedir(), ".cache"), "aksara-frontend-template");
const app = join(root, "apps/frontend-template");
// The build validates src/env.ts too. These values never reach the output: the last step checks that.
const PLACEHOLDER = "build-only-secret-0000000000000000000";
const env = { ...process.env, API_URL: "http://build-only.invalid", ADMIN_BFF_SECRET: PLACEHOLDER };

mkdirSync(app, { recursive: true });
for (const name of readdirSync(app)) {
  if (!["node_modules", "bun.lock"].includes(name)) rmSync(join(app, name), { recursive: true, force: true });
}
cpSync(source, app, { recursive: true });

function step(name: string, command: string[], cwd = app): void {
  const started = performance.now();
  const run = Bun.spawnSync(command, { cwd, env, stdout: "pipe", stderr: "pipe", timeout: 180_000 });
  const seconds = ((performance.now() - started) / 1000).toFixed(1);
  if (run.exitCode === 0) {
    console.log(`${name}: ok (${seconds} s)`);
    return;
  }
  console.error(`${name}: failed\n${run.stdout.toString()}${run.stderr.toString()}`);
  process.exit(1);
}

step("install", ["bun", "install"]);
step("types", ["bun", "run", "check"]);
step("tests", ["bun", "run", "test"]);
step("greps", ["bun", join(import.meta.dir, "../.agents/skills/frontend-verify/scripts/verify-greps.ts"), "--root", root]);
step("build", ["bun", "run", "build"]);
const leak = Bun.spawnSync(["grep", "-rl", PLACEHOLDER, "build"], { cwd: app }).stdout.toString();
if (leak) {
  console.error(`build: a private value is in the output:\n${leak}`);
  process.exit(1);
}
if (!process.argv.includes("--no-browser")) step("browser", ["bun", "test/e2e.ts"]);
console.log("check-frontend-template: ok");
