#!/usr/bin/env bun
// UAT helpers (docs/architecture/0009-uat-phase.md). Run from the repo root.
//   bun scripts/uat.ts guard                         exit 1 unless DATABASE_URL names a `_uat_` database (AB1)
//   bun scripts/uat.ts matrix <results.json>         print the AC rows of a Playwright JSON result as a Markdown table
// A test title starts with its ACn tags ("AC3 ..." or "AC2, AC3 ..."). A test without a tag is
// `untraced`: it is listed, and it never counts as a pass (AC13).
import { readFileSync } from "node:fs";

/** The database name of `url` when it holds `_uat_`; throws otherwise. */
export function guardDatabaseUrl(url: string | undefined): string {
    if (!url) throw new Error("DATABASE_URL is not set");
    // Only the path segment is the database name: a user name or a query with `_uat_` does not count.
    const name = decodeURIComponent(new URL(url).pathname.replace(/^\//, ""));
    if (!name.includes("_uat_")) {
        throw new Error(`DATABASE_URL names "${name}", not a UAT database: the name needs _uat_`);
    }
    return name;
}

type Attachment = { name: string; path?: string };
type Result = { status?: string; attachments?: Attachment[] };
type Spec = { title: string; tests: { status: string; results: Result[] }[] };
type Suite = { title?: string; specs?: Spec[]; suites?: Suite[] };

export type MatrixRow = {
    ac: string;
    test: string;
    result: "passed" | "failed" | "skipped" | "untraced";
    video: string | null;
    screenshot: string | null;
};

const TAGS = /^((?:AC\d+)(?:\s*,\s*AC\d+)*)\b/;

/** Each spec with the titles of its `describe` blocks. The root suite is the file, not a describe. */
function specs(suite: Suite, describes: string[] = []): { spec: Spec; describes: string[] }[] {
    return [
        ...(suite.specs ?? []).map((spec) => ({ spec, describes })),
        ...(suite.suites ?? []).flatMap((child) => specs(child, [...describes, child.title ?? ""])),
    ];
}

function outcome(spec: Spec): "passed" | "failed" | "skipped" {
    const statuses = spec.tests.map((t) => t.status);
    if (statuses.every((s) => s === "skipped")) return "skipped";
    // "flaky" passed on a retry: the report shows it as failed, so a rerun gets attention.
    return statuses.every((s) => s === "expected") ? "passed" : "failed";
}

/** The last attachment of `name` in the last result of the spec, or null. */
function media(spec: Spec, name: string): string | null {
    const results = spec.tests.flatMap((t) => t.results);
    const last = results[results.length - 1];
    const hits = (last?.attachments ?? []).filter((a) => a.name === name && a.path);
    return hits[hits.length - 1]?.path ?? null;
}

/**
 * One row per ACn tag of each test, in report order. The tags come from the test title and from
 * the titles of its `describe` blocks. A test without a tag is one `untraced` row.
 */
export function uatMatrix(report: { suites?: Suite[] }): MatrixRow[] {
    return (report.suites ?? [])
        .flatMap((root) => specs(root))
        .flatMap(({ spec, describes }) => {
            const titles = [...describes, spec.title];
            const test = titles.join(" › ");
            const video = media(spec, "video");
            const screenshot = media(spec, "screenshot");
            const tags = [...new Set(titles.flatMap((t) => (TAGS.exec(t)?.[1] ?? "").split(",")).map((t) => t.trim()).filter(Boolean))];
            if (tags.length === 0) return [{ ac: "untraced", test, result: "untraced" as const, video, screenshot }];
            const result = outcome(spec);
            return tags.map((ac) => ({ ac, test, result, video, screenshot }));
        });
}

function main(): void {
    const [command, file] = process.argv.slice(2);
    if (command === "guard") {
        console.log(`uat guard: ${guardDatabaseUrl(process.env.DATABASE_URL)}`);
        return;
    }
    if (command === "matrix" && file) {
        const rows = uatMatrix(JSON.parse(readFileSync(file, "utf8")));
        console.log("| AC | Test | Result | Video | Screenshot |");
        console.log("|---|---|---|---|---|");
        for (const r of rows) {
            console.log(`| ${r.ac} | ${r.test} | ${r.result} | ${r.video ?? "–"} | ${r.screenshot ?? "–"} |`);
        }
        return;
    }
    throw new Error("usage: bun scripts/uat.ts guard | matrix <results.json>");
}

if (import.meta.main) {
    try {
        main();
    } catch (error) {
        console.error(`uat: ${error instanceof Error ? error.message : String(error)}`);
        process.exit(1);
    }
}
