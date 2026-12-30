#!/usr/bin/env bun
import { existsSync } from "node:fs";
import { lstat, readFile, readdir, readlink } from "node:fs/promises";
import { posix, resolve } from "node:path";

// Regression checks for the workflow owned by docs/ai-development-flow.md.
// The repo installs no Git hooks (flow §8.2): CI and branch-finish run it.

/** The exact block in docs/ai-development-flow.md. */
export const REQUIRED = [
    "Phases: start-feature -> feature-discovery -> feature-design -> feature-plan -> feature-context-load -> feature-execute -> branch-finish",
    "Bug: bug-fix",
    "BE entry: feature-context-load -> backend-dev-flow",
    "FE entry: feature-context-load -> frontend-dev-flow",
    "Gates: backend-security-review, backend-code-review, frontend-security-review, frontend-code-review",
    "Verify: backend-verify, frontend-verify",
    "Modes: 1 = Full execution, 2 = Step-by-step",
    "Team: solo | team; positions SA, ARC, BE, FE, QA; QA report docs/qa/<date>-<topic>.md",
];

/** Contract lines that name no skill. */
const NOT_ROUTED = ["Modes:", "Team:"];

/** The project skills own every phase: a required skill never has the form `<plugin>:<skill>` (flow, introduction). */
const PLUGIN_SKILL = /REQUIRED (?:SUB-)?SKILL\b[^\n]*?[`\s][a-z][a-z-]*:[a-z][a-z-]+/;

/** Codex loads at most this many bytes of AGENTS.md (`project_doc_max_bytes` default) and drops the rest. */
export const AGENTS_MD_BUDGET = 32768;

function localPath(value: unknown): value is string {
    return typeof value === "string" && value.trim().length > 0 &&
        !value.startsWith("/") && !/[\\:\u0000-\u001f]/.test(value) &&
        !value.split("/").includes("..");
}

async function text(path: string): Promise<string | undefined> {
    try {
        return await readFile(path, "utf8");
    } catch {
        return undefined;
    }
}

/**
 * Checks the workflow-contract block, the skill frontmatter, the `.claude/skills` symlink,
 * the Gemini guidelines, the inline `references/...` and `templates/...` paths, the team mode,
 * the plugin ban, and the size of AGENTS.md. Files are read only; their contents never run.
 */
export async function checkWorkflow(root: string): Promise<string[]> {
    const errors: string[] = [];
    const canonical = ".agents/skills";

    let skills: string[] = [];
    try {
        skills = (await readdir(resolve(root, canonical), { withFileTypes: true }))
            .filter((entry) => entry.isDirectory()).map((entry) => entry.name).sort();
    } catch {
        errors.push(`Cannot read skill directory: ${canonical}`);
    }

    const bodies = new Map<string, string>();
    for (const name of skills) {
        const body = await text(resolve(root, canonical, name, "SKILL.md"));
        if (body === undefined) {
            errors.push(`Missing SKILL.md: ${name}`);
            continue;
        }
        bodies.set(name, body);
        const front = /^---\r?\n([\s\S]*?)\r?\n---/.exec(body)?.[1];
        const declared = front && /^name:\s*(.+)$/m.exec(front)?.[1]?.trim();
        if (!front || !/^description:\s*\S/m.test(front)) errors.push(`Missing frontmatter: ${name}`);
        else if (declared !== name) errors.push(`Frontmatter name differs: ${name}`);
    }

    try {
        const mirror = resolve(root, ".claude/skills");
        if (!(await lstat(mirror)).isSymbolicLink()) errors.push(".claude/skills must be a symlink");
        else if (posix.normalize(await readlink(mirror)) !== "../.agents/skills") {
            errors.push(".claude/skills must point to ../.agents/skills");
        }
    } catch {
        errors.push("Missing .claude/skills symlink");
    }

    const flow = await text(resolve(root, "docs/ai-development-flow.md")) ?? "";
    const start = "<!-- workflow-contract:start -->";
    const end = "<!-- workflow-contract:end -->";
    const startIndex = flow.indexOf(start);
    const endIndex = flow.indexOf(end);
    const markersValid = flow.split(start).length === 2 && flow.split(end).length === 2 && startIndex < endIndex;
    const lines = markersValid ? flow.slice(startIndex + start.length, endIndex).trim().split(/\r?\n/) : [];
    if (!markersValid || lines.length !== REQUIRED.length || lines.some((line, i) => line !== REQUIRED[i])) {
        errors.push("Invalid workflow contract block");
    }
    const routed = new Set(REQUIRED.filter((line) => !NOT_ROUTED.some((prefix) => line.startsWith(prefix)))
        .flatMap((line) => line.match(/[a-z]+(?:-[a-z]+)+/g) ?? []));
    for (const name of routed) {
        if (!bodies.has(name)) errors.push(`Missing routed skill: ${name}`);
    }

    const team = await text(resolve(root, "docs/team.md")) ?? "";
    if (!/^Mode: (solo|team)$/m.test(team)) errors.push("docs/team.md needs a line `Mode: solo` or `Mode: team`");

    try {
        const parsed: unknown = JSON.parse(await readFile(resolve(root, ".gemini/settings.json"), "utf8"));
        if (typeof parsed !== "object" || parsed === null || !("guidelines" in parsed) || !Array.isArray(parsed.guidelines)) {
            errors.push("Invalid Gemini guidelines");
        } else {
            for (const item of parsed.guidelines) {
                if (!localPath(item)) errors.push("Invalid local guideline path");
                else if (await text(resolve(root, item)) === undefined) errors.push(`Missing guideline: ${item}`);
            }
        }
    } catch {
        errors.push("Cannot parse Gemini settings");
    }

    for (const [name, body] of bodies) {
        for (const match of body.matchAll(/`((?:references|templates)\/[^`\s]+)`/g)) {
            const reference = match[1];
            if (reference === undefined) continue;
            if (!localPath(reference)) errors.push(`Invalid reference in ${name}: ${reference}`);
            else if (/[<>{}*?]/.test(reference)) continue;
            else if (!existsSync(resolve(root, canonical, name, reference))) {
                errors.push(`Missing reference: ${name}/${reference}`);
            }
        }
    }

    const instructions = ["AGENTS.md", "CLAUDE.md", "GEMINI.md", "POLICY.md", "docs/ai-development-flow.md"];
    for (const path of new Bun.Glob(".agents/**/*.md").scanSync({ cwd: root, dot: true })) instructions.push(path);
    for (const path of instructions) {
        if (PLUGIN_SKILL.test(await text(resolve(root, path)) ?? "")) errors.push(`Plugin skill required in ${path}`);
    }
    try {
        const settings = JSON.parse(await readFile(resolve(root, ".claude/settings.json"), "utf8"));
        const plugins = Object.values(settings.enabledPlugins ?? {});
        if (plugins.length === 0 || plugins.some((on) => on !== false)) {
            errors.push(".claude/settings.json must turn the workflow plugin off (enabledPlugins)");
        }
    } catch {
        errors.push("Cannot parse .claude/settings.json");
    }

    const agents = await text(resolve(root, "AGENTS.md"));
    const size = agents === undefined ? 0 : Buffer.byteLength(agents, "utf8");
    if (size > AGENTS_MD_BUDGET) {
        errors.push(`AGENTS.md is ${size} bytes; the Codex project doc budget is ${AGENTS_MD_BUDGET}`);
    }

    return [...new Set(errors)].sort();
}

if (import.meta.main) {
    const errors = await checkWorkflow(resolve(import.meta.dir, ".."));
    for (const error of errors) console.error(error);
    console.log(`workflow-check: ${errors.length} error`);
    process.exitCode = errors.length === 0 ? 0 : 1;
}
