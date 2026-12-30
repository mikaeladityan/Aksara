#!/usr/bin/env bun
// Checks that every required env key of `Config::from_env` is set in the CI workflow env block.
// `bin/migrate` shares `Config`, so a missing key fails the backend job at `cargo run --bin migrate`.
//   bun scripts/check-ci-env.ts
import { readFileSync } from "node:fs";

const CONFIG = "apps/core-api/src/config.rs";
const WORKFLOW = ".github/workflows/ci.yml";

/** Keys read with `required("NAME")` in config.rs. */
export function requiredKeys(configSource: string): string[] {
    return [...configSource.matchAll(/required\("([A-Z0-9_]+)"\)/g)].map((m) => m[1] ?? "");
}

/** Keys of the top-level `env:` block of the workflow (the first `env:` at column 0). */
export function workflowEnvKeys(workflowSource: string): string[] {
    const lines = workflowSource.split("\n");
    const start = lines.findIndex((line) => line === "env:");
    if (start < 0) return [];
    const keys: string[] = [];
    for (const line of lines.slice(start + 1)) {
        if (line.trim() === "" || line.startsWith("  #")) continue;
        const m = /^ {2}([A-Z0-9_]+):/.exec(line);
        if (!m) break;
        keys.push(m[1] ?? "");
    }
    return keys;
}

export function missingKeys(configSource: string, workflowSource: string): string[] {
    const present = new Set(workflowEnvKeys(workflowSource));
    return requiredKeys(configSource).filter((key) => !present.has(key));
}

if (import.meta.main) {
    const missing = missingKeys(readFileSync(CONFIG, "utf8"), readFileSync(WORKFLOW, "utf8"));
    for (const key of missing) console.error(`${WORKFLOW}: env block has no ${key} (required by ${CONFIG})`);
    process.exit(missing.length === 0 ? 0 : 1);
}
