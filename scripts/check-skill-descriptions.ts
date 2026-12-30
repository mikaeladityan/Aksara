#!/usr/bin/env bun
// Checks the length of every skill description in .agents/skills/*/SKILL.md.
// The agent loads all descriptions in each session. Over its budget, it drops some of them.
// MAX_CHARS is the Agent Skills spec limit (agentskills.io/specification, `description`: 1-1024).
// MAX_TOTAL keeps the whole listing inside the agent's listing budget.
//   bun scripts/check-skill-descriptions.ts
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { YAML } from "bun";

const SKILLS = ".agents/skills";
const MAX_CHARS = 1024;
const MAX_TOTAL = 11000;

/** The `description` of the SKILL.md frontmatter, or null. */
export function readDescription(source: string): string | null {
    const frontmatter = source.split(/^---$/m)[1];
    if (frontmatter === undefined) return null;
    const data = YAML.parse(frontmatter) as { description?: unknown } | null;
    return typeof data?.description === "string" ? data.description : null;
}

export function readSkillDescriptions(dir: string): Record<string, string | null> {
    const out: Record<string, string | null> = {};
    for (const name of readdirSync(dir).sort()) {
        const file = join(dir, name, "SKILL.md");
        if (existsSync(file)) out[name] = readDescription(readFileSync(file, "utf8"));
    }
    return out;
}

export function descriptionErrors(descriptions: Record<string, string | null>): string[] {
    const errors: string[] = [];
    let total = 0;
    for (const [name, description] of Object.entries(descriptions)) {
        if (description === null || description.trim() === "") {
            errors.push(`${name}: no description`);
            continue;
        }
        total += description.length;
        if (description.length > MAX_CHARS) {
            errors.push(`${name}: description has ${description.length} characters (max ${MAX_CHARS})`);
        }
    }
    if (total > MAX_TOTAL) errors.push(`total: ${total} description characters (max ${MAX_TOTAL})`);
    return errors;
}

if (import.meta.main) {
    const errors = descriptionErrors(readSkillDescriptions(SKILLS));
    for (const error of errors) console.error(`${SKILLS}: ${error}`);
    process.exit(errors.length === 0 ? 0 : 1);
}
