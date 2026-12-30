#!/usr/bin/env bun
// Deterministic backend rule checks shared by backend-verify, backend-code-review, and CI.
// Prints every hit with its rule id and `path:line`, and exits 1 when any check has a violation.
//
//   bun .agents/skills/backend-verify/scripts/check-backend-rules.ts [--candidates]
//
// Checks (rules/architecture.md, ADR 0006):
//   A01  a module folder without mod.rs; a utils.rs, helpers.rs, common.rs, or misc.rs in a module
//   A02  another module's repository or model is imported directly (only XxxService is allowed),
//        through `crate::modules::`, `api::modules::`, or `super::` paths, identity modules included
//   A03  a cycle between modules; a domain module that reaches an identity folder; admin/ and
//        main/ that reach each other
//   A04  SQL (`sqlx::query*`, `query!`, `QueryBuilder`) outside repository.rs or repository/;
//        `axum` in service.rs or service/
//   A06  a global (`static` with OnceLock, LazyLock, Mutex, an atomic, ...; `static mut`;
//        `lazy_static!`; `thread_local!`) in a module
//   D04  format!( inside a repository file. A static scan cannot tell SQL built from a string
//        from a bound value such as format!("%{name}%") passed to push_bind (rules/data.md),
//        so D04 is review-only: it never fails the run. --candidates prints the lines for the
//        reviewer, who decides with the rule.
//   G16  a source file above 500 lines, test code not counted, also in crates/*/src. LARGE_FILES holds
//        the older files with their size as the limit: lower a number, never raise one
//   H08  a handler that documents no `x-permission`, or another one than its `require` call. Without a key it is
//        `authenticated` (with bearer security) or `public`; `x-reference` needs `require_reference`
// A01, A03, A04, and A06 skip test code: an item under #[cfg(test)], and every file below a
// `#[cfg(test)] mod x;` declaration. A02 also reads test code and apps/core-api/tests.
// Comments and string literals are blanked before a check reads a line.
// G01 (unwrap/expect/panic) is not here: clippy enforces it with -D warnings.
//
// --root <dir> scans <dir>/apps/core-api instead of the repo: use it for probes in a scratch
// folder, never create probe files under the real apps/.

import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { basename, dirname, join, relative, resolve, sep } from "node:path";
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
const src = join(root, "apps", "core-api", "src");
const modulesDir = join(src, "modules");
const tests = join(root, "apps", "core-api", "tests");
const candidates = process.argv.includes("--candidates");

const IDENTITIES = new Set(["admin", "portal"]);
const MAX_LINES = 500;
/** Files from before G16. The value is the limit of that file. Remove a line when its file is split. */
const LARGE_FILES: Record<string, number> = {};
const FORBIDDEN_NAMES = new Set(["utils", "helpers", "common", "misc"]);

const walk = (dir: string, out: string[] = []): string[] => {
    for (const name of readdirSync(dir)) {
        const path = join(dir, name);
        if (statSync(path).isDirectory()) walk(path, out);
        else if (name.endsWith(".rs")) out.push(path);
    }
    return out;
};

/**
 * Blank out comments, string literals, and char literals, so a check sees code only. The state
 * carries across lines: a SQL string or a block comment often spans several lines.
 */
const codeOnly = (lines: string[]): string[] => {
    let blockDepth = 0;
    let rawHashes: number | null = null; // null: not in a string; -1: normal string; n: raw r#..#
    return lines.map((line) => {
        let out = "";
        let i = 0;
        while (i < line.length) {
            const ch = line[i];
            const next = line[i + 1];
            if (blockDepth > 0) {
                if (ch === "*" && next === "/") {
                    blockDepth -= 1;
                    i += 2;
                } else if (ch === "/" && next === "*") {
                    blockDepth += 1;
                    i += 2;
                } else i += 1;
                continue;
            }
            if (rawHashes !== null) {
                if (rawHashes < 0 && ch === "\\") {
                    i += 2;
                    continue;
                }
                if (ch === '"' && line.slice(i + 1, i + 1 + Math.max(rawHashes, 0)) === "#".repeat(Math.max(rawHashes, 0))) {
                    i += 1 + Math.max(rawHashes, 0);
                    rawHashes = null;
                    out += '"';
                    continue;
                }
                i += 1;
                continue;
            }
            if (ch === "/" && next === "/") break;
            if (ch === "/" && next === "*") {
                blockDepth = 1;
                i += 2;
                continue;
            }
            const raw = /\w/.test(line[i - 1] ?? "") ? null : line.slice(i).match(/^b?r(#*)"/);
            if (raw) {
                rawHashes = raw[1].length;
                out += '"';
                i += raw[0].length;
                continue;
            }
            if (ch === '"') {
                rawHashes = -1;
                out += '"';
                i += 1;
                continue;
            }
            if (ch === "'") {
                // A char literal, not a lifetime: '{', '\n', '\u{7f}'.
                const lit = line.slice(i).match(/^'(?:\\(?:x[0-9a-fA-F]{2}|u\{[0-9a-fA-F]+\}|.)|[^\\'])'/);
                if (lit) {
                    out += "' '";
                    i += lit[0].length;
                    continue;
                }
            }
            out += ch;
            i += 1;
        }
        return out;
    });
};

type TestScan = {
    /** Per line: null for normal code, else the inline module name of the test item ("" when unnamed). */
    testLine: Array<string | null>;
    /** Child modules declared with `#[cfg(test)] mod x;`. */
    testChildren: string[];
};

/** Find the #[cfg(test)] items of a file in its code-only lines. */
const scanTests = (code: string[]): TestScan => {
    const testLine: Array<string | null> = code.map(() => null);
    const testChildren: string[] = [];
    if (code.some((l) => /^\s*#!\[cfg\(test\)\]/.test(l))) return { testLine: code.map(() => ""), testChildren };
    for (let i = 0; i < code.length; i += 1) {
        const attr = code[i].match(/^\s*#\[cfg\(test\)\]/);
        if (!attr) continue;
        // The item may follow on the same line or after more attributes and blank lines.
        let j = i;
        let text = code[i].slice(attr[0].length);
        while (/^\s*(#\[[^\]]*\]\s*)*$/.test(text) && j + 1 < code.length) {
            j += 1;
            text = code[j];
        }
        const decl = text.match(/^\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;/);
        if (decl) {
            testChildren.push(decl[1]);
            for (let k = i; k <= j; k += 1) testLine[k] = "";
            i = j;
            continue;
        }
        const name = text.match(/\bmod\s+(\w+)\s*\{/)?.[1] ?? "";
        let depth = 0;
        let opened = false;
        let end = j;
        for (let k = j; k < code.length; k += 1) {
            const part = k === j ? text : code[k];
            let done = false;
            for (const ch of part) {
                if (ch === "{") {
                    depth += 1;
                    opened = true;
                } else if (ch === "}") depth -= 1;
                else if (ch === ";" && !opened && depth === 0) done = true;
                if (done || (opened && depth === 0)) break;
            }
            end = k;
            if (done || (opened && depth === 0)) break;
        }
        for (let k = i; k <= end; k += 1) testLine[k] = name;
        i = end;
    }
    return { testLine, testChildren };
};

/** Rust module path of a source file: src/modules/admin/auth/service.rs -> modules::admin::auth::service. */
const rustPath = (file: string): string[] => {
    const parts = relative(src, file).replace(/\.rs$/, "").split(sep);
    const last = parts[parts.length - 1];
    if (last === "mod" || ((last === "lib" || last === "main") && parts.length === 1)) parts.pop();
    return parts;
};

/** The folder that holds the child module files of a source file. */
const childDir = (file: string): string => {
    const name = basename(file);
    return name === "mod.rs" || (dirname(file) === src && (name === "lib.rs" || name === "main.rs"))
        ? dirname(file)
        : join(dirname(file), name.replace(/\.rs$/, ""));
};

/** The module a path below `modules` belongs to: `members`, or `admin/auth` in an identity folder. */
const moduleId = (segs: string[]): string | null => {
    if (segs.length === 0) return null;
    if (IDENTITIES.has(segs[0])) return segs.length >= 2 ? `${segs[0]}/${segs[1]}` : null;
    return segs[0];
};

const isIdentity = (id: string): boolean => id.includes("/");

/**
 * Expand a Rust use-tree into full paths: `a::{b, c::{d, e}}` -> a::b, a::c::d, a::c::e.
 * Brace depth is tracked, so nested lists and `self` work. `x as y` keeps `x`.
 */
const expandUseTree = (tree: string): string[] => {
    const t = tree.replace(/\s+as\s+\w+/g, "").replace(/\s+/g, "");
    const brace = t.indexOf("{");
    if (brace === -1) return [t.replace(/::self$/, "")];
    const prefix = t.slice(0, brace).replace(/::$/, "");
    let depth = 0;
    let start = brace + 1;
    const items: string[] = [];
    for (let i = brace; i < t.length; i += 1) {
        const ch = t[i];
        if (ch === "{") depth += 1;
        else if (ch === "}") {
            depth -= 1;
            if (depth === 0) {
                items.push(t.slice(start, i));
                break;
            }
        } else if (ch === "," && depth === 1) {
            items.push(t.slice(start, i));
            start = i + 1;
        }
    }
    return items
        .filter((x) => x.trim() !== "")
        .flatMap((item) => expandUseTree(item).map((p) => (p === "self" || p === "" ? prefix : `${prefix}::${p}`)));
};

/** Every path a unit names: the expanded tree of a `use`, or the inline paths of other code. */
const pathsIn = (text: string): string[] => {
    const m = text.match(/^\s*(?:pub(?:\([^)]*\))?\s+)?use\s+(.+?);/);
    if (m) return expandUseTree(m[1]);
    return [...text.matchAll(/\b(?:crate|api|super|self)(?:::\w+)+/g)].map((x) => x[0]);
};

/** Resolve a path to its crate-absolute segments; null for a bare name (a local item or a crate). */
const resolvePath = (path: string, base: string[] | null): string[] | null => {
    const parts = path.split("::");
    if (parts[0] === "crate" || parts[0] === "core_api") return parts.slice(1);
    if (base === null) return null;
    let at = parts[0] === "self" ? 1 : 0;
    let current = base;
    while (parts[at] === "super") {
        current = current.slice(0, -1);
        at += 1;
    }
    return at === 0 ? null : [...current, ...parts.slice(at)];
};

/** The module a path reaches, and the segments after the module name. */
const targetOf = (path: string, base: string[] | null): { id: string; rest: string[] } | null => {
    const abs = resolvePath(path, base);
    if (!abs || abs[0] !== "modules") return null;
    const id = moduleId(abs.slice(1));
    if (!id) return null;
    return { id, rest: abs.slice(1 + id.split("/").length) };
};

type Unit = { line: number; text: string; shown: string; test: string | null };

/** Join each multi-line `use` statement into one unit (rustfmt wraps long use-trees). */
const unitsOf = (code: string[], original: string[], testLine: Array<string | null>): Unit[] => {
    const units: Unit[] = [];
    for (let i = 0; i < code.length; i += 1) {
        let j = i;
        let joined = code[i];
        if (/^\s*(?:pub(?:\([^)]*\))?\s+)?use\s/.test(code[i])) {
            while (j + 1 < code.length && !joined.includes(";")) {
                j += 1;
                joined += " " + code[j].trim();
            }
        }
        units.push({ line: i + 1, text: joined, shown: original[i], test: testLine[i] });
        i = j;
    }
    return units;
};

const SQL = /\bsqlx::query\w*|\bquery(?:_as|_scalar|_file\w*)?!\s*\(|\bQueryBuilder\b/;
const GLOBAL =
    /^\s*(?:pub(?:\([^)]*\))?\s+)?static\s+(?:mut\b|\w+\s*:[^=]*\b(?:OnceLock|LazyLock|Lazy|OnceCell|Mutex|RwLock|Atomic\w*|RefCell|Cell)\b)|\blazy_static!|\bthread_local!/;

/** Permission variant -> key, from the serde names of the registry. */
const registryKeys = (): Map<string, string> => {
    const file = join(src, "permission.rs");
    const text = existsSync(file) ? readFileSync(file, "utf8") : "";
    return new Map([...text.matchAll(/#\[serde\(rename = "([^"]+)"\)\]\s*(\w+)/g)].map((m) => [m[2], m[1]]));
};

/** H08: one message per handler whose documented key and required key do not agree. */
const contractKeyErrors = (text: string, keys: Map<string, string>): Array<{ line: number; message: string }> => {
    const starts = [...text.matchAll(/#\[utoipa::path\(/g)].map((m) => m.index);
    return starts.flatMap((start, i) => {
        const next = text.slice(start, starts[i + 1] ?? text.length);
        // Only this handler: rustfmt puts the closing brace of a function at the start of a line. A helper below
        // it, a comment, and a string do not count as its gate.
        const fn = next.search(/^(?:pub(?:\([^)]*\))? )?(?:async )?fn /m);
        const end = next.indexOf("\n}", fn);
        const block = next.slice(0, fn === -1 || end === -1 ? undefined : end);
        const lines = block.split("\n");
        const codeLines = codeOnly(lines);
        const code = codeLines.join("\n");
        // The key sits in a string, so read the raw line, but only where the annotation has real code.
        const head = fn === -1 ? lines.length : next.slice(0, fn).split("\n").length - 1;
        const annotation = lines.filter((_, n) => n < head && /\bjson!\(/.test(codeLines[n])).join("\n");
        const line = text.slice(0, start).split("\n").length;
        const documented = annotation.match(/"x-permission"\s*=\s*json!\("([^"]+)"\)/)?.[1];
        const reference = annotation.match(/"x-reference"\s*=\s*json!\("([^"]+)"\)/)?.[1];
        const variant = code.match(/\brequire\(\s*Permission::(\w+)/)?.[1];
        // No key: a session is enough, or the operation is public (S01).
        const keyless = /\bsecurity\(/.test(code) ? "authenticated" : "public";
        const required = variant ? (keys.get(variant) ?? `unknown variant ${variant}`) : keyless;
        if (reference) {
            // Reference::EventPackage -> event_package
            const wanted = code
                .match(/\brequire_reference\([^)]*Reference::(\w+)/)?.[1]
                ?.replace(/(?<!^)([A-Z])/g, "_$1")
                .toLowerCase();
            return wanted === reference ? [] : [{ line, message: `documents reference ${reference}, but requires ${wanted ?? "none"}` }];
        }
        if (!documented) return [{ line, message: `documents no x-permission; the handler requires ${required}` }];
        if (documented === required) return [];
        return [{ line, message: `documents ${documented}, but requires ${required}` }];
    });
};

type Hit = { id: string; where: string; shown: string; message: string; reviewOnly?: boolean };

const main = (): void => {
    if (!existsSync(src)) {
        if (rootArg) {
            // A typed scratch root that holds nothing is a mistake, not a clean result.
            console.error(`check-backend-rules: ${src} not found under --root`);
            process.exit(2);
        }
        console.log("check-backend-rules: apps/core-api/src not found; nothing to check");
        return;
    }
    // Any other traversal error (unreadable directory, broken symlink) propagates: a scan that
    // silently skips files would pass without checking anything.
    const files = [...walk(src), ...(existsSync(tests) ? walk(tests) : [])];
    const scanned = new Map<string, { original: string[]; code: string[]; scan: TestScan }>();
    for (const file of files) {
        const original = readFileSync(file, "utf8").split("\n");
        const code = codeOnly(original);
        scanned.set(file, { original, code, scan: scanTests(code) });
    }

    // A file below a `#[cfg(test)] mod x;` declaration is test code, with all its children.
    const testPrefixes: string[] = [];
    for (const [file, { scan }] of scanned) {
        for (const child of scan.testChildren) {
            testPrefixes.push(join(childDir(file), `${child}.rs`), join(childDir(file), child) + sep);
        }
    }
    const isTestFile = (file: string): boolean =>
        file.startsWith(tests + sep) || testPrefixes.some((p) => file === p || file.startsWith(p));

    const hits: Hit[] = [];
    const where = (file: string, line?: number) => `${relative(root, file)}${line ? `:${line}` : ""}`;
    const edges = new Map<string, Map<string, string>>(); // from -> to -> first location

    for (const [file, { original, code, scan }] of scanned) {
        const inModules = file.startsWith(modulesDir + sep);
        const inSrc = file.startsWith(src + sep);
        const testFile = isTestFile(file);
        const own = inModules ? moduleId(rustPath(file).slice(1)) : null;
        const rel = relative(modulesDir, file).split(sep);
        const isRepository = basename(file) === "repository.rs" || rel.includes("repository");
        const isService = basename(file) === "service.rs" || rel.includes("service");
        for (const unit of unitsOf(code, original, scan.testLine)) {
            const test = testFile || unit.test !== null;
            const base = inSrc ? [...rustPath(file), ...(unit.test ? [unit.test] : [])] : null;
            const loc = where(file, unit.line);
            const shown = unit.shown;
            for (const path of pathsIn(unit.text)) {
                const target = targetOf(path, base);
                if (!target || target.id === own) continue;
                if (target.rest[0] === "repository" || target.rest[0] === "model") {
                    hits.push({ id: "A02", where: loc, shown, message: `imports ${target.id}'s ${target.rest[0]}; use the other module's XxxService` });
                }
                if (!own || test) continue;
                if (!edges.has(own)) edges.set(own, new Map());
                const out = edges.get(own);
                if (out && !out.has(target.id)) out.set(target.id, loc);
                if (!isIdentity(own) && isIdentity(target.id)) {
                    hits.push({ id: "A03", where: loc, shown, message: `domain module ${own} imports identity module ${target.id} (ADR 0006)` });
                } else if (isIdentity(own) && isIdentity(target.id) && own.split("/")[0] !== target.id.split("/")[0]) {
                    hits.push({ id: "A03", where: loc, shown, message: `${own} imports ${target.id}: admin/ and main/ never import each other (ADR 0006)` });
                }
            }
            if (isRepository && basename(file) === "repository.rs" && /\bformat!\(/.test(unit.text)) {
                hits.push({ id: "D04", where: loc, shown, reviewOnly: true, message: "format!( in a repository: a violation when it builds SQL, fine when it builds a bound value (D04)" });
            }
            if (!inModules || test) continue;
            if (!isRepository && SQL.test(unit.text)) {
                hits.push({ id: "A04", where: loc, shown, message: "SQL outside repository.rs; move the query into the module's repository" });
            }
            if (isService && /\baxum\b/.test(unit.text)) {
                hits.push({ id: "A04", where: loc, shown, message: "axum in a service; the handler owns HTTP types and status codes" });
            }
            if (GLOBAL.test(unit.text)) {
                hits.push({ id: "A06", where: loc, shown, message: "global state in a module; construct it in AppState::new and pass it in" });
            }
        }
    }

    const keys = registryKeys();
    for (const [file, { original }] of scanned) {
        if (!file.startsWith(modulesDir + sep) || isTestFile(file)) continue;
        for (const { line, message } of contractKeyErrors(original.join("\n"), keys)) {
            hits.push({ id: "H08", where: where(file, line), shown: "", message });
        }
    }

    const crates = join(root, "crates");
    const crateFiles = existsSync(crates)
        ? readdirSync(crates)
              .map((name) => join(crates, name, "src"))
              .filter((dir) => existsSync(dir))
              .flatMap((dir) => walk(dir))
        : [];
    const crateTests: string[] = [];
    const sizes = new Map<string, number>();
    const countLines = (code: string[], scan: TestScan): number =>
        scan.testLine.filter((name) => name === null).length - (code.at(-1) === "" ? 1 : 0);
    for (const file of crateFiles) {
        const code = codeOnly(readFileSync(file, "utf8").split("\n"));
        const scan = scanTests(code);
        const name = basename(file);
        const children = name === "mod.rs" || name === "lib.rs" ? dirname(file) : file.replace(/\.rs$/, "");
        for (const child of scan.testChildren) crateTests.push(join(children, `${child}.rs`), join(children, child) + sep);
        sizes.set(file, countLines(code, scan));
    }
    for (const [file, { code, scan }] of scanned) if (!isTestFile(file)) sizes.set(file, countLines(code, scan));
    for (const [file, size] of sizes) {
        if (crateTests.some((p) => file === p || file.startsWith(p))) continue;
        const path = relative(root, file).split(sep).join("/");
        const limit = LARGE_FILES[path] ?? MAX_LINES;
        if (size > limit) hits.push({ id: "G16", where: path, shown: "", message: `${size} lines without tests (limit ${limit}); split it by responsibility inside its module` });
    }

    if (existsSync(modulesDir)) {
        const moduleDirs = readdirSync(modulesDir)
            .filter((n) => statSync(join(modulesDir, n)).isDirectory())
            .flatMap((n) =>
                IDENTITIES.has(n)
                    ? readdirSync(join(modulesDir, n))
                          .filter((m) => statSync(join(modulesDir, n, m)).isDirectory())
                          .map((m) => join(modulesDir, n, m))
                    : [join(modulesDir, n)],
            );
        for (const dir of moduleDirs) {
            if (!existsSync(join(dir, "mod.rs"))) {
                hits.push({ id: "A01", where: where(dir), shown: "", message: "module folder without mod.rs (rules/architecture.md → A01)" });
            }
        }
        for (const file of walk(modulesDir)) {
            const segs = relative(modulesDir, file).replace(/\.rs$/, "").split(sep);
            if (segs.some((s) => FORBIDDEN_NAMES.has(s))) {
                hits.push({ id: "A01", where: where(file), shown: "", message: "a utils/helpers/common/misc file is a new layer kind; name it after what it does" });
            }
        }
    }

    // A03 cycles: a depth-first search reports each cycle once, rotated to start at its smallest module.
    const seen = new Set<string>();
    const cycles = new Map<string, string>();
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
        if (seen.has(node)) return;
        for (const next of edges.get(node)?.keys() ?? []) visit(next, [...stack, node]);
        seen.add(node);
    };
    for (const node of [...edges.keys()].sort()) visit(node, []);
    for (const [cycle, loc] of cycles) {
        hits.push({ id: "A03", where: `cycle: ${cycle}`, shown: "", message: `first edge at ${loc}; move the shared part to a third module or use an event (A03)` });
    }

    let violations = 0;
    let reviewOnly = 0;
    for (const hit of hits) {
        if (hit.reviewOnly && !candidates) continue;
        if (hit.reviewOnly) reviewOnly += 1;
        else violations += 1;
        const text = hit.shown.trim() ? `: ${hit.shown.trim().slice(0, 120)}` : "";
        console.log(`${hit.id}${hit.reviewOnly ? " (review only)" : ""} ${hit.where}${text}`);
        console.log(`     ${hit.message}`);
    }
    if (violations > 0) {
        console.log(`\ncheck-backend-rules: ${violations} violation(s)${reviewOnly ? `, ${reviewOnly} review-only candidate(s)` : ""}.`);
        process.exit(1);
    }
    console.log(`check-backend-rules: no violation (A01, A02, A03, A04, A06, G16, H08)${reviewOnly ? `; ${reviewOnly} D04 review-only candidate(s) above` : ""}`);
};

main();
