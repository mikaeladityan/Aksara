#!/usr/bin/env bun
// Backend quality gate (backend-verify). Runs the eight steps in order from the repo root and
// stops at the first failure. Prints each command before it runs and a summary at the end.
//
//   bun .agents/skills/backend-verify/scripts/backend-verify.ts [--skip a,b] [--only a,b]
//
// Steps: fmt, sqlx, clippy, test, deny, openapi, web, rules.
// The sqlx step uses an exported DATABASE_URL, else .env (sqlx-cli only reads .env from the cwd).

import { existsSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, "..", "..", "..", "..");

type Step = {
    id: string;
    rule: string;
    commands: string[][];
    env?: Record<string, string>;
};

// sqlx runs before clippy and test: with SQLX_OFFLINE=true a changed query! fails to compile
// until .sqlx is regenerated, so the regeneration must come first.
const ALL = ["fmt", "sqlx", "clippy", "test", "deny", "openapi", "web", "rules"] as const;

const parse = (argv: string[]): { skip: Set<string>; only: Set<string> | null } => {
    const skip = new Set<string>();
    let only: Set<string> | null = null;
    for (let i = 0; i < argv.length; i += 1) {
        const value = argv[i + 1];
        if (argv[i] === "--skip" && value) {
            value.split(",").forEach((s) => skip.add(s.trim()));
            i += 1;
        } else if (argv[i] === "--only" && value) {
            only = new Set(value.split(",").map((s) => s.trim()));
            i += 1;
        } else {
            console.error(`backend-verify: unknown argument ${argv[i]}`);
            process.exit(2);
        }
    }
    if (only && skip.size > 0) {
        console.error("backend-verify: use --only or --skip, not both");
        process.exit(2);
    }
    for (const id of [...skip, ...(only ?? [])]) {
        if (!(ALL as readonly string[]).includes(id)) {
            console.error(`backend-verify: unknown step ${id}; steps: ${ALL.join(", ")}`);
            process.exit(2);
        }
    }
    return { skip, only };
};

const databaseUrl = (): string | null => {
    const envFile = join(root, ".env");
    if (!existsSync(envFile)) return null;
    const line = readFileSync(envFile, "utf8")
        .split("\n")
        .find((l) => l.startsWith("DATABASE_URL="));
    return line ? line.slice("DATABASE_URL=".length).trim().replace(/^["']|["']$/g, "") : null;
};

const steps: Step[] = [
    // fmt only checks; a verify run must not rewrite the tree it verifies (run `cargo fmt --all`
    // yourself when it fails).
    { id: "fmt", rule: "G13", commands: [["cargo", "fmt", "--all", "--", "--check"]] },
    {
        id: "sqlx",
        rule: "D06",
        commands: [
            ["cargo", "sqlx", "prepare", "--workspace", "--", "--all-targets", "--all-features"],
            ["cargo", "sqlx", "prepare", "--workspace", "--check", "--", "--all-targets", "--all-features"],
        ],
        // An exported DATABASE_URL wins (CI, a worktree with its own database); .env
        // is the fallback for a local checkout.
        env: { DATABASE_URL: process.env.DATABASE_URL ?? databaseUrl() ?? "" },
    },
    { id: "clippy", rule: "G01–G11, C02", commands: [["cargo", "clippy", "--workspace", "--all-targets", "--", "-D", "warnings"]] },
    { id: "test", rule: "T04", commands: [["cargo", "test", "--workspace"]] },
    { id: "deny", rule: "S08, G15", commands: [["cargo", "deny", "check"]] },
    {
        id: "openapi",
        rule: "H07",
        commands: [
            ["bun", "turbo", "run", "openapi", "--filter=core-api"],
            ["git", "diff", "--stat", "apps/core-api/openapi.json"],
        ],
    },
    { id: "web", rule: "H06", commands: [["bun", "turbo", "run", "check", "--filter=...core-api"]] },
    {
        id: "rules",
        rule: "A01–A04, A06",
        commands: [["bun", join(here, "check-backend-rules.ts")]],
    },
];

const main = (): void => {
    const { skip, only } = parse(process.argv.slice(2));
    if (!existsSync(join(root, "Cargo.toml"))) {
        console.error("backend-verify: no Cargo.toml at the repo root; nothing to verify");
        process.exit(2);
    }
    const results: string[] = [];
    for (const step of steps) {
        const selected = only ? only.has(step.id) : !skip.has(step.id);
        if (!selected) {
            results.push(`${step.id} ⏭️ skipped`);
            continue;
        }
        if (step.id === "sqlx" && !step.env?.DATABASE_URL) {
            console.error("backend-verify: sqlx step needs DATABASE_URL (exported, or in .env)");
            results.push("sqlx ❌ no DATABASE_URL");
            print(results);
            process.exit(1);
        }
        for (const cmd of step.commands) {
            console.log(`\n$ ${cmd.join(" ")}`);
            const r = spawnSync(cmd[0], cmd.slice(1), {
                cwd: root,
                stdio: "inherit",
                env: { ...process.env, ...(step.env ?? {}) },
            });
            if (r.status !== 0) {
                results.push(`${step.id} ❌ failed (${step.rule})`);
                print(results);
                process.exit(1);
            }
        }
        results.push(`${step.id} ✅`);
    }
    print(results);
};

const print = (results: string[]): void => {
    console.log("\nBackend verification:");
    for (const line of results) console.log(`- ${line}`);
};

main();
