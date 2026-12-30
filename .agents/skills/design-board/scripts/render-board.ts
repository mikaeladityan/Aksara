#!/usr/bin/env bun
// Render a design board into one local HTML file.
// Inputs (all optional, at least one): a board JSON with option cards, a module docs folder,
// a plan file. Mermaid and marked are inlined from assets/vendor, so the page works offline.
//
//   bun .agents/skills/design-board/scripts/render-board.ts \
//     [--board <path.json>] [--module <docs/modules/<m>>] [--doc <file.md>]... \
//     [--plan <docs/plans/<file>.md>] [--uat <docs/uat/<file>.md>] [--out <path.html>] [--open]
//
// --uat renders a UAT report and embeds each PNG it links (relative, inside docs/uat/) as an
// "Evidence" gallery. The Markdown report stays the record; the board is a local view.
// Output default: .design-board/<topic>.html (gitignored).
//
// It refuses to write when a Mermaid sequence message holds `;` or `#`: Mermaid ends the
// statement at `;` and reads `#` as an entity code, so the diagram shows "Syntax error".
// It also refuses a plan `Depends` cell with a token that is not a task id.

import { closeSync, constants, existsSync, lstatSync, mkdirSync, openSync, readFileSync, readdirSync, realpathSync, renameSync, unlinkSync, writeSync } from "node:fs";
import { basename, dirname, join, relative, resolve, sep } from "node:path";
import { spawn } from "node:child_process";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const assets = join(here, "..", "assets");
// The skill lives at <root>/.agents/skills/design-board; the default output goes to <root>/.design-board.
const repoRoot = resolve(here, "..", "..", "..", "..");

type Options = {
    board?: string;
    module?: string;
    docs: string[];
    plan?: string;
    uat?: string;
    out?: string;
    open: boolean;
};

const parseArgs = (argv: string[]): Options => {
    const options: Options = { docs: [], open: false };
    for (let i = 0; i < argv.length; i += 1) {
        const arg = argv[i];
        const next = (): string => {
            const value = argv[i + 1];
            if (value === undefined || value.startsWith("--")) {
                throw new Error(`${arg} needs a value`);
            }
            i += 1;
            return value;
        };
        switch (arg) {
            case "--board":
                options.board = next();
                break;
            case "--module":
                options.module = next();
                break;
            case "--doc":
                options.docs.push(next());
                break;
            case "--plan":
                options.plan = next();
                break;
            case "--uat":
                options.uat = next();
                break;
            case "--out":
                options.out = next();
                break;
            case "--open":
                options.open = true;
                break;
            default:
                throw new Error(`unknown argument: ${arg}`);
        }
    }
    if (!options.board && !options.module && options.docs.length === 0 && !options.plan && !options.uat) {
        throw new Error("pass at least one of --board, --module, --doc, --plan, --uat");
    }
    return options;
};

const read = (path: string): string => {
    if (!existsSync(path)) {
        throw new Error(`file not found: ${path}`);
    }
    return readFileSync(path, "utf8");
};

// A sequence arrow (`->>`, `-->>`, `->`, `-->`, `-x`, `--x`, `-)`, `--)`) or a note, then its text.
const SEQUENCE_MESSAGE = /^\s*(?:[^:]*?(?:-->>|->>|-->|->|--x|-x|--\)|-\))[^:]*|(?:Note|note)\b[^:]*):(.*)$/;

/** Each `;` or `#` in a Mermaid sequence message of `text`, as `<name>:<line>: <reason>`. */
export const sequenceMessageErrors = (name: string, text: string): string[] => {
    const errors: string[] = [];
    // The fence that opened the current block (``` or ~~~, three or more), or null outside one.
    let fence: string | null = null;
    let inMermaid = false;
    let inSequence = false;
    text.split("\n").forEach((line, index) => {
        const trimmed = line.trim();
        if (fence === null) {
            // CommonMark: a fence line has at most three leading spaces.
            const open = /^ {0,3}(`{3,}|~{3,})\s*(\S*)/.exec(line);
            if (open) {
                fence = open[1] ?? null;
                inMermaid = open[2] === "mermaid";
                inSequence = false;
            }
            return;
        }
        // CommonMark: the same character, at least as long, and nothing after it.
        if (new RegExp(`^ {0,3}${fence[0] === "`" ? "`" : "~"}{${fence.length},}\\s*$`).test(line)) {
            fence = null;
            inMermaid = false;
            return;
        }
        if (!inMermaid) return;
        if (trimmed.startsWith("sequenceDiagram")) {
            inSequence = true;
            return;
        }
        const message = inSequence ? SEQUENCE_MESSAGE.exec(line)?.[1] : undefined;
        if (message === undefined) return;
        if (message.includes(";")) {
            errors.push(`${name}:${index + 1}: \`;\` in a sequence message ends the statement; use a comma`);
        }
        if (message.includes("#")) {
            errors.push(`${name}:${index + 1}: \`#\` in a sequence message starts an entity code; write it out`);
        }
    });
    return errors;
};

// A task id as the plan table writes it: T1, T2b, T10.
const TASK_ID = /^T\d+[a-z]?$/;

/**
 * Each plan task row whose `Depends` cell holds a token that is not a task id, as
 * `<name>:<line>: <reason>`. The board draws the graph from that cell; a range such as `T1–T4`
 * or a note becomes a node name that Mermaid cannot parse.
 */
export const planDependsErrors = (name: string, text: string): string[] => {
    const lines = text.split("\n");
    const header = lines.findIndex((l) => /^\|\s*#\s*\|/.test(l) && /Depends/.test(l));
    if (header === -1) return [];
    const iDep = lines[header].split("|").map((c) => c.trim()).indexOf("Depends");
    const errors: string[] = [];
    for (let i = header + 2; i < lines.length && lines[i].startsWith("|"); i += 1) {
        const cells = lines[i].split("|").map((c) => c.trim());
        if (!TASK_ID.test(cells[1] ?? "")) continue;
        for (const token of (cells[iDep] ?? "").split(",").map((t) => t.trim())) {
            if (token === "" || token === "–" || token === "-" || TASK_ID.test(token)) continue;
            errors.push(`${name}:${i + 1}: Depends "${token}" is not a task id; list each id with commas`);
        }
    }
    return errors;
};

/** Every `mermaid` string of a board JSON (cards and nested values), with its JSON path. */
export const boardMermaid = (value: unknown, where = "board"): { where: string; source: string }[] => {
    if (Array.isArray(value)) return value.flatMap((item, i) => boardMermaid(item, `${where}[${i}]`));
    if (value === null || typeof value !== "object") return [];
    return Object.entries(value).flatMap(([key, item]) =>
        key === "mermaid" && typeof item === "string"
            ? [{ where: `${where}.mermaid`, source: item }]
            : boardMermaid(item, `${where}.${key}`),
    );
};

// A Markdown link to a relative .png: [alt](path.png).
const PNG_LINK = /\[([^\]]*)\]\(([^)\s]+\.png)\)/g;
const PNG_SIGNATURE = Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]);

/**
 * Each PNG that a UAT report links, once, in report order, as a data URI. A link must resolve
 * inside `uatRoot` (docs/uat/), must not be a symlink, and must be a real PNG. A UAT PNG passed
 * the BR14 check before its commit, so the board shows only committed evidence.
 */
export const uatEvidence = (
    reportPath: string,
    report: string,
    uatRoot: string,
): { name: string; alt: string; dataUri: string }[] => {
    const root = resolve(uatRoot);
    const seen = new Set<string>();
    const evidence: { name: string; alt: string; dataUri: string }[] = [];
    for (const match of report.matchAll(PNG_LINK)) {
        const [, alt = "", link = ""] = match;
        const path = resolve(dirname(reportPath), link);
        if (link.startsWith("/") || !path.startsWith(`${root}${sep}`)) {
            throw new Error(`--uat link ${link} is outside ${root}`);
        }
        const name = relative(root, path);
        if (seen.has(name)) continue;
        seen.add(name);
        if (!existsSync(path) && !isLink(path)) throw new Error(`--uat link ${link}: file not found`);
        if (isLink(path)) throw new Error(`--uat link ${link} is a symlink; refusing to read it`);
        // The check above is lexical. A symlinked folder on the way could still lead outside.
        if (!realpathSync(path).startsWith(`${realpathSync(root)}${sep}`)) {
            throw new Error(`--uat link ${link} resolves outside ${root} through a symlinked folder`);
        }
        const bytes = readFileSync(path);
        if (!bytes.subarray(0, PNG_SIGNATURE.length).equals(PNG_SIGNATURE)) {
            throw new Error(`--uat link ${link} is not a PNG`);
        }
        evidence.push({ name, alt, dataUri: `data:image/png;base64,${bytes.toString("base64")}` });
    }
    return evidence;
};

const isLink = (path: string): boolean => {
    try {
        return lstatSync(path).isSymbolicLink();
    } catch {
        return false;
    }
};

// README first, then the fixed module-documentation order, then anything else.
const DOC_ORDER = ["README.md", "data.md", "flow.md", "api.md", "ui.md"];
const docRank = (name: string): number => {
    const index = DOC_ORDER.indexOf(name);
    return index === -1 ? DOC_ORDER.length : index;
};

const main = (): void => {
    const options = parseArgs(process.argv.slice(2));

    const board = options.board ? (JSON.parse(read(options.board)) as Record<string, unknown>) : null;

    const moduleDocs = options.module
        ? readdirSync(options.module)
              .filter((name) => name.endsWith(".md"))
              .sort((a, b) => docRank(a) - docRank(b) || a.localeCompare(b))
              .map((name) => ({ name, text: read(join(options.module as string, name)) }))
        : [];
    if (options.module && moduleDocs.length === 0) {
        throw new Error(`no .md file in ${options.module}`);
    }

    // --doc files (an architecture record, a design note) render after the module docs, in flag order.
    const docs = [...moduleDocs, ...options.docs.map((path) => {
        if (!path.endsWith(".md")) throw new Error(`--doc needs a .md file: ${path}`);
        return { name: basename(path), text: read(path) };
    })];

    const plan = options.plan ? { name: basename(options.plan), text: read(options.plan) } : null;

    // --uat: the report renders as a doc, and its PNGs become the evidence gallery.
    let evidence: { name: string; alt: string; dataUri: string }[] = [];
    if (options.uat) {
        if (!options.uat.endsWith(".md")) throw new Error(`--uat needs a .md file: ${options.uat}`);
        const text = read(options.uat);
        evidence = uatEvidence(options.uat, text, join(repoRoot, "docs", "uat"));
        docs.push({ name: basename(options.uat), text });
    }

    const syntaxErrors = [
        ...[...docs, ...(plan ? [plan] : [])].flatMap((doc) => sequenceMessageErrors(doc.name, doc.text)),
        ...(plan ? planDependsErrors(plan.name, plan.text) : []),
        ...boardMermaid(board).flatMap(({ where, source }) =>
            sequenceMessageErrors(where, `\`\`\`mermaid\n${source}\n\`\`\``),
        ),
    ];
    if (syntaxErrors.length > 0) {
        throw new Error(`Mermaid diagrams would not parse:\n${syntaxErrors.join("\n")}`);
    }

    const topic =
        (typeof board?.topic === "string" && board.topic) ||
        (options.module && basename(resolve(options.module))) ||
        (plan && plan.name.replace(/\.md$/, "")) ||
        (options.uat && `uat-${basename(options.uat).replace(/\.md$/, "")}`) ||
        "board";

    const data = {
        topic,
        generatedAt: new Date().toISOString(),
        sources: {
            board: options.board ?? null,
            module: options.module ?? null,
            docs: options.docs,
            plan: options.plan ?? null,
            uat: options.uat ?? null,
        },
        board,
        docs,
        plan,
        evidence,
    };

    const template = read(join(assets, "board.html"));
    const mermaidJs = read(join(assets, "vendor", "mermaid.min.js"));
    const markedJs = read(join(assets, "vendor", "marked.umd.js"));
    const purifyJs = read(join(assets, "vendor", "purify.min.js"));
    // JSON inside a <script> tag: escape "<" so "</script>" in a doc cannot close the tag.
    const payload = JSON.stringify(data).replace(/</g, "\\u003c");

    // Function replacers: the vendor code contains "$" sequences that String.replace would expand.
    const html = template
        .replace("/*__MARKED__*/", () => markedJs)
        .replace("/*__PURIFY__*/", () => purifyJs)
        .replace("/*__MERMAID__*/", () => mermaidJs)
        .replace("/*__DATA__*/null", () => payload);

    const safeTopic = topic.replace(/[^a-zA-Z0-9._-]+/g, "-");
    const boardDir = join(repoRoot, ".design-board");
    const out = resolve(options.out ?? join(boardDir, `${safeTopic}.html`));
    if (!out.startsWith(`${boardDir}/`)) {
        throw new Error(`--out must stay inside ${boardDir}`);
    }
    // The check above is lexical. Symlinks could still send the write outside the repo, so:
    // 1. .design-board itself must be a real directory;
    // 2. every ancestor between it and the target is checked with lstat before it is created;
    // 3. the file is opened with O_NOFOLLOW, which also rejects a dangling symlink target.
    if (!existsSync(boardDir)) mkdirSync(boardDir);
    if (lstatSync(boardDir).isSymbolicLink() || realpathSync(boardDir) !== boardDir) {
        throw new Error(`${boardDir} is a symlink; refusing to write through it`);
    }
    let dir = boardDir;
    for (const part of relative(boardDir, dirname(out)).split(sep).filter(Boolean)) {
        dir = join(dir, part);
        if (existsSync(dir)) {
            if (lstatSync(dir).isSymbolicLink()) throw new Error(`${dir} is a symlink; refusing to write through it`);
        } else {
            mkdirSync(dir);
        }
    }
    // 4. The HTML is written to a brand-new file (O_EXCL: the inode is ours, never an existing
    //    hard link to a file elsewhere), then renamed over the target. A rename replaces the
    //    directory entry and never truncates the old inode, so a hard link at the target
    //    cannot be used to overwrite another file.
    const { O_WRONLY, O_CREAT, O_EXCL, O_NOFOLLOW } = constants;
    const tmp = join(dirname(out), `.${basename(out)}.${process.pid}.${Date.now()}.tmp`);
    const fd = openSync(tmp, O_WRONLY | O_CREAT | O_EXCL | O_NOFOLLOW, 0o644);
    try {
        writeSync(fd, html);
    } finally {
        closeSync(fd);
    }
    if (existsSync(out) && lstatSync(out).isSymbolicLink()) {
        unlinkSync(tmp);
        throw new Error(`${out} is a symlink; refusing to replace it`);
    }
    renameSync(tmp, out);
    console.log(`board written: ${out}`);

    if (options.open) {
        const opener = process.platform === "darwin" ? "open" : "xdg-open";
        spawn(opener, [out], { stdio: "ignore", detached: true }).unref();
    }
};

if (import.meta.main) {
    try {
        main();
    } catch (error) {
        console.error(`render-board: ${error instanceof Error ? error.message : String(error)}`);
        process.exit(1);
    }
}
