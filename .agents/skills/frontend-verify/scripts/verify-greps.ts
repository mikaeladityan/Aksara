#!/usr/bin/env bun
// Canonical frontend greps (frontend-verify step 6). One source for frontend-verify,
// frontend-code-review, and CI. Exits 1 on any hit.
//
//   bun .agents/skills/frontend-verify/scripts/verify-greps.ts [--include-ui]
//
// --include-ui drops the src/components/ui/** exclusion (run once after a shadcn-svelte add).
// Runs from any cwd: it resolves the repo from its own location and scans every web app under
// apps/ (a folder with vite.config.ts) plus packages/ui and packages/web-core. --root <dir> scans
// <dir> instead: use it for probes in a scratch folder, never under the real apps/.

import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { dirname, join, relative, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
// --root <dir> scans <dir>/apps/... instead of the repo (probes in a scratch folder). It is a
// CLI flag, not an environment variable, so a verify or CI run cannot be redirected by the
// caller's environment.
const rootArg = ((): string | null => {
    const i = process.argv.indexOf("--root");
    if (i === -1) return null;
    const v = process.argv[i + 1];
    if (!v || v.startsWith("--")) {
        console.error("--root needs a directory");
        process.exit(2);
    }
    return v;
})();
const root = rootArg ? resolve(rootArg) : resolve(here, "..", "..", "..", "..");
// Scan targets: every web app under apps/ (a folder with vite.config.ts; apps/core-api is Rust) and the
// shared packages that ship UI or server code.
const targets = (): string[] => {
    const apps = join(root, "apps");
    const found = existsSync(apps)
        ? readdirSync(apps)
              .sort()
              .map((name) => join(apps, name))
              .filter((dir) => statSync(dir).isDirectory() && existsSync(join(dir, "vite.config.ts")))
        : [];
    const packages = ["ui", "web-core"].map((name) => join(root, "packages", name)).filter((dir) => existsSync(dir));
    return [...found, ...packages];
};
const includeUi = process.argv.includes("--include-ui");

const walk = (dir: string, out: string[] = []): string[] => {
    if (!existsSync(dir)) return out;
    for (const name of readdirSync(dir)) {
        const path = join(dir, name);
        if (statSync(path).isDirectory()) walk(path, out);
        else out.push(path);
    }
    return out;
};

const PALETTES =
    "slate|gray|zinc|neutral|stone|red|orange|amber|yellow|lime|green|emerald|teal|cyan|sky|blue|indigo|violet|purple|fuchsia|pink|rose";
const PREFIXES =
    "bg|text|border-[xytrblse]|border|ring-offset|ring|fill|stroke|outline|divide|from|via|to|decoration|shadow|accent|caret|placeholder";

// DS-T04: arbitrary text sizes, in px. `em` is always a hit: its size depends on the parent.
const TEXT_SIZE = /text-\[(?:length:)?([0-9.]+)(px|rem|em|pt)\]/g;
const PX_PER: Record<string, number> = { px: 1, rem: 16, pt: 4 / 3 };
const tooSmall = (value: string | undefined, unit: string | undefined): boolean => {
    if (!value || !unit) return false;
    if (unit === "em") return true;
    const size = Number(value);
    const factor = PX_PER[unit];
    return Number.isNaN(size) || factor === undefined || size * factor < 10;
};

type Check = {
    id: string;
    rule: string;
    pattern: RegExp;
    /** A second test on a line the pattern matched; a hit needs both. */
    hit?: (line: string) => boolean;
    roots: string[];
    include?: (file: string) => boolean;
    exclude?: (file: string) => boolean;
    /** A path check: every included file is one hit, whatever its content. */
    pathOnly?: boolean;
};

// Paths are compared with "/" separators on every platform.
const posix = (f: string) => f.split(sep).join("/");
const underUi = (f: string) => posix(f).includes("src/components/ui/");
const underPrint = (f: string) => posix(f).includes("src/components/print/");
const isTest = (f: string) => /\.test\.ts$/.test(f);
const isServer = (f: string) => /(^|\/)server\//.test(posix(f)) || /\.server\.(test\.)?ts$/.test(f);
// Every text file under the roots counts, SVG included. Only raster images and fonts are skipped.
const isSource = (f: string) => !/\.(png|jpg|jpeg|gif|webp|ico|woff2?|ttf|otf|eot)$/.test(f);

// The folders that hold screens: an app keeps them in src/lib and src/routes, packages/ui in src/components.
const SCREENS = ["src/lib/features", "src/lib/components", "src/routes", "src/components"];

// The keys of the backend registry, so a new action word is known at once.
const registry = join(root, "apps", "core-api", "src", "permission.rs");
const registryKeys = existsSync(registry)
    ? [...readFileSync(registry, "utf8").matchAll(/#\[serde\(rename = "([a-z_]+:[a-z_]+)"\)\]/g)].map((m) => m[1])
    : [];
// The action words of `rbac` §1 catch a key that the registry does not hold (yet, or any more).
const KEY_BY_HAND = new RegExp(
    `(["'\`])(?:${["[a-z]+(?:_[a-z]+)*:(?:read|write|import|export|print|publish|refund|void|approve|grade|reset)", ...registryKeys].join("|")})\\1`,
);

const CHECKS: Check[] = [
    {
        id: "6a",
        rule: "FU02 / DS-C01 named Tailwind palettes",
        pattern: new RegExp(`(${PREFIXES})-(${PALETTES})-[0-9]{2,3}`),
        roots: SCREENS,
        exclude: (f) => (!includeUi && underUi(f)) || underPrint(f),
    },
    {
        id: "6b",
        rule: "FU02 / DS-C02 hex, rgb(), hsl(), oklch() literals in components",
        // 6- and 8-digit hex anywhere; 3- and 4-digit hex only in a Tailwind arbitrary value or a
        // quoted string, so "Soal #123" in text is not a hit.
        pattern:
            /#(?:[0-9a-fA-F]{8}|[0-9a-fA-F]{6})\b|\[#[0-9a-fA-F]{3,4}\]|['"`]#[0-9a-fA-F]{3,4}['"`]|\b(rgba?|hsla?|oklch|oklab|lch|lab)\(/,
        roots: SCREENS,
        include: (f) => /\.(svelte|ts)$/.test(f),
        exclude: underPrint,
    },
    {
        id: "6c",
        rule: "FU01 / DS-N02 native controls in features and routes",
        pattern:
            /<(select|dialog|button|table)(?![.\w-])|type=["'{]*(date|time|month|week|datetime-local|checkbox|radio|range)\b|(^|[^.\w$])(window\.)?(alert|confirm|prompt)\(|<(div|span|a|td|th|p|img|svg|li|label)\b[^>]*\stitle=/,
        roots: ["src/lib/features", "src/lib/components", "src/routes"],
        exclude: isTest,
    },
    {
        id: "6d",
        rule: "FD05 deprecated TanStack Query methods",
        pattern:
            /\b(ensureQueryData|prefetchQuery|fetchQuery|prefetchInfiniteQuery|fetchInfiniteQuery|ensureInfiniteQueryData)\b/,
        roots: ["src"],
    },
    {
        id: "6e",
        rule: "FA02 openapi-fetch only in server code",
        // A type-only import is erased at build time and is not a hit.
        pattern: /^(?!\s*import\s+type\b).*['"]openapi-fetch['"]/,
        roots: ["src"],
        exclude: isServer,
    },
    {
        id: "6f",
        rule: "FS02 no token or session in browser storage; no document.cookie",
        // No trailing \b, so 'authToken' still matches.
        pattern: /\b(localStorage|sessionStorage)\b.*\b(token|session|auth|jwt|bearer)|document\.cookie/i,
        roots: ["src"],
    },
    {
        id: "6g",
        rule: "DS-S01 radius from --radius only, DS-C06 no bg-black, no arbitrary px sizes",
        // rounded-xl|2xl|3xl|4xl (with a side or corner prefix) and rounded-[...]; bg-black;
        // h|w|size|min/max-w|h|ring set to a literal px value. calc(), var(), and tokens pass.
        pattern:
            /\brounded(-[a-z]{1,2})?-(xl|2xl|3xl|4xl)\b|\brounded(-[a-z]{1,2})?-\[|\bbg-black\b|\b(h|w|size|min-w|min-h|max-w|max-h|ring)-\[[0-9.]+px\]/,
        roots: SCREENS,
        exclude: (f) => (!includeUi && underUi(f)) || underPrint(f),
    },
    {
        id: "6h",
        rule: "DS-T04 no text below 10px; no arbitrary em text size",
        // `hit` converts the size to px and compares the number: a regex cannot (0.6200rem, 9.99px).
        pattern: /text-\[(?:length:)?[0-9.]+(?:px|rem|em|pt)\]/,
        hit: (line) => [...line.matchAll(TEXT_SIZE)].some(([, value, unit]) => tooSmall(value, unit)),
        roots: SCREENS,
        // components/ui too, without --include-ui: a primitive's text size reaches every screen.
        exclude: underPrint,
    },
    {
        id: "6i",
        rule: "FA01 / ADR 0007 a feature component outside a components/ folder",
        pattern: /^/,
        pathOnly: true,
        roots: ["src/lib/features"],
        include: (f) => f.endsWith(".svelte") && !/\/components\/[^/]+$/.test(posix(f)),
    },
    {
        id: "6k",
        rule: "DS-C10 no text color with an opacity modifier",
        // text-<token>/<n> with any variant prefix. A size with a line height (text-sm/6) passes.
        pattern: /(?<![\w-])text-(?!(?:xs|sm|base|lg|[2-9]?xl)\/)[a-z][a-z-]*\/\d+/,
        roots: SCREENS,
        exclude: underPrint,
    },
    {
        id: "6l",
        rule: "FT04 / FT08 legacy Svelte syntax and removed SvelteKit modules",
        // `$:` counts only at the start of a line, so the text "Harga $: 5" passes.
        pattern:
            /^\s*export let\b|^\s*\$:\s|\son:[a-z]+[=|\s>]|<slot\b|\bcreateEventDispatcher\b|['"](\$app\/stores|\$app\/environment|svelte\/store|\$env\/[^'"]*|\$lib(\/[^'"]*)?)['"]/,
        roots: ["src"],
    },
    {
        id: "6m",
        rule: "FS03 no raw HTML: {@html} needs a sanitizer and an approved exception",
        pattern: /\{@html\b/,
        roots: ["src"],
    },
    {
        id: "6n",
        rule: "DS-M01 no toast.error and no toast.warning: an error stays on screen",
        pattern: /\btoast\.(error|warning)\b/,
        roots: SCREENS,
        // A test may assert that no error toast shows.
        exclude: (f) => underPrint(f) || isTest(f),
    },
    {
        id: "6o",
        rule: "FA07 no state in a module: the server shares it between requests",
        // Column 0 means module scope in a formatted .ts file.
        pattern:
            /^(export\s+)?let\s|^(export\s+)?(const|let|var)\s+\w+[^=]*=\s*(\$state\b|new QueryClient\b)/,
        roots: ["src"],
        include: (f) => f.endsWith(".ts"),
        exclude: isTest,
    },
    {
        id: "6p",
        rule: "FS12 no permission key by hand: ask for the operation (rbac)",
        pattern: KEY_BY_HAND,
        roots: ["src"],
        // The permission editor gives each key its Indonesian label.
        exclude: (f) => isTest(f) || posix(f).endsWith("/permission-labels.ts") || posix(f).includes("src/lib/generated/"),
    },
];

// FA03: the import graph between the src/lib/features/<feature>/ folders of one web app has no cycle.
// Tests may import any feature, so they add no edge. Returns one line per cycle.
const FEATURE_IMPORT = /\bfrom\s+["']#lib\/features\/([\w-]+)|\bimport\s+["']#lib\/features\/([\w-]+)/g;
const featureCycles = (web: string): string[] => {
    const features = join(web, "src", "lib", "features");
    const edges = new Map<string, Map<string, string>>(); // from -> to -> first location
    for (const file of walk(features).filter((f) => /\.(ts|svelte)$/.test(f) && !isTest(f))) {
        const from = relative(features, file).split(sep)[0];
        readFileSync(file, "utf8")
            .split("\n")
            .forEach((line, i) => {
                for (const m of line.matchAll(FEATURE_IMPORT)) {
                    const to = m[1] ?? m[2];
                    if (!to || to === from) continue;
                    if (!edges.has(from)) edges.set(from, new Map());
                    const out = edges.get(from);
                    if (out && !out.has(to)) out.set(to, `${relative(root, file)}:${i + 1}`);
                }
            });
    }
    // Depth-first search; each cycle is reported once, rotated to start at its smallest feature.
    const cycles = new Map<string, string>();
    const done = new Set<string>();
    const visit = (node: string, stack: string[]): void => {
        const at = stack.indexOf(node);
        if (at !== -1) {
            const cycle = stack.slice(at);
            const start = cycle.indexOf([...cycle].sort()[0]);
            const ordered = [...cycle.slice(start), ...cycle.slice(0, start)];
            const key = [...ordered, ordered[0]].join(" -> ");
            if (!cycles.has(key)) cycles.set(key, edges.get(ordered[0])?.get(ordered[1] ?? ordered[0]) ?? "");
            return;
        }
        if (done.has(node)) return;
        for (const next of edges.get(node)?.keys() ?? []) visit(next, [...stack, node]);
        done.add(node);
    };
    for (const node of [...edges.keys()].sort()) visit(node, []);
    return [...cycles].map(([cycle, loc]) => `${relative(root, features)}: ${cycle} (first edge ${loc})`);
};

const main = (): void => {
    const dirs = targets();
    if (dirs.length === 0) {
        console.log("verify-greps: SKIPPED (no web app or package found); report 6a–6p as skipped, not as passed");
        return;
    }
    let hits = 0;
    for (const check of CHECKS) {
        const files = dirs
            .flatMap((web) =>
                check.roots
                    .flatMap((r) => {
                        const p = join(web, r);
                        return existsSync(p) && statSync(p).isDirectory() ? walk(p) : existsSync(p) ? [p] : [];
                    })
                    .filter(isSource)
                    .filter((f) => (check.include ? check.include(f) : true))
                    .filter((f) => !(check.exclude && check.exclude(relative(web, f)))),
            );
        let checkHits = 0;
        for (const file of files) {
            if (check.pathOnly) {
                if (checkHits === 0) console.log(`\n[${check.id}] ${check.rule}`);
                checkHits += 1;
                console.log(`  ${relative(root, file)}`);
                continue;
            }
            readFileSync(file, "utf8")
                .split("\n")
                .forEach((line, i) => {
                    if (check.pattern.test(line) && (!check.hit || check.hit(line))) {
                        if (checkHits === 0) console.log(`\n[${check.id}] ${check.rule}`);
                        checkHits += 1;
                        console.log(`  ${relative(root, file)}:${i + 1}: ${line.trim().slice(0, 160)}`);
                    }
                });
        }
        hits += checkHits;
    }
    const cycles = dirs.flatMap(featureCycles);
    if (cycles.length > 0) {
        console.log("\n[6j] FA03 an import cycle between features");
        for (const cycle of cycles) console.log(`  ${cycle}`);
        hits += cycles.length;
    }
    if (hits > 0) {
        console.log(`\nverify-greps: ${hits} hit(s); each one is a finding with the rule id above.`);
        process.exit(1);
    }
    console.log("verify-greps: no hit (6a–6p)");
};

main();
