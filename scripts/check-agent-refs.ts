// Checks that the agent docs and skills name only things that exist: paths, package scripts, and
// skills. It also finds leftovers of another project. Run: bun run check:refs
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { join, relative } from "node:path";

export interface Problem {
  file: string;
  line: number;
  message: string;
}

const SKILL_COUNT = 40;
const ENTRY_FILES = ["AGENTS.md", "CLAUDE.md", "GEMINI.md", "POLICY.md", "README.md"];
const ENTRY_DIRS = ["docs", ".agents", "scripts", ".github"];
const PLANNED = "scripts/planned-paths.json";
/** Upstream text of a vendored skill. The files that this repo adds to it stay checked. */
const VENDORED = [".agents/skills/sap-fiori/", ".agents/skills/lessons-learned/", "docs/lessons/lessons.mjs"];
const LOCAL = /\/(SOURCE|references\/project-adapter)\.md$/;
/** Built from parts, so this file does not match its own rule. */
const FORBIDDEN = new RegExp(
  [
    ...[["sirku", "lasi"], ["flam", "boyan"], ["manda", "lika"], ["klin", "ik"], ["clin", "ic"], ["vet", "erin"]].map((p) => p.join("")),
    // Every route sits under /admin or /portal (ADR 0006).
    ["/api", "v1"].join("/"),
  ].join("|"),
  "gi",
);
const BINARY = /\.(png|jpe?g|webp|gif|ico|woff2?|pdf)$/;
const PATH = /`((?:apps|packages|crates|docs|scripts|\.agents|\.github|\.claude|\.gemini)\/[^`\s]*)`/g;
const SCRIPT_FILE = /\bbun (?:test )?((?:\.\/)?(?:scripts|\.agents)\/[^\s`'"),;]+)/g;
const PACKAGE_SCRIPT = /\bbun run (?:--cwd (\S+) )?([a-z][\w:-]*)/g;
const SKILL = /`((?:backend|frontend|feature)-[a-z-]+)`/g;
const PLATFORM = /\bplatform::([a-z_]+|[A-Z]\w*)\b(?!!)/g;
const EXAMPLE = /[<>*{}…$[\]]|\.\.\./;

function walk(dir: string): string[] {
  if (!existsSync(dir)) return [];
  return readdirSync(dir, { withFileTypes: true }).flatMap((e) => {
    const path = join(dir, e.name);
    if (e.name === "vendor" || e.name === "node_modules") return [];
    if (e.isDirectory()) return walk(path);
    return e.isFile() ? [path] : [];
  });
}

function packageScripts(root: string, cwd = "."): Set<string> {
  const file = join(root, cwd, "package.json");
  if (!existsSync(file)) return new Set();
  return new Set(Object.keys(JSON.parse(readFileSync(file, "utf8")).scripts ?? {}));
}

const clean = (raw: string) => raw.replace(/^\.\//, "").replace(/[#:].*$/, "").replace(/[.,]$/, "");

export function checkAgentRefs(root: string, options = { skills: SKILL_COUNT }): Problem[] {
  const problems: Problem[] = [];
  const files = [...ENTRY_FILES.map((f) => join(root, f)).filter(existsSync), ...ENTRY_DIRS.flatMap((d) => walk(join(root, d)))];
  const skillsDir = join(root, ".agents/skills");
  const skills = readdirSync(skillsDir).filter((n) => statSync(join(skillsDir, n)).isDirectory()).sort();
  const planned: string[] = existsSync(join(root, PLANNED)) ? JSON.parse(readFileSync(join(root, PLANNED), "utf8")).paths : [];

  const platform = join(root, "crates/platform/src");
  const lib = existsSync(join(platform, "lib.rs")) ? readFileSync(join(platform, "lib.rs"), "utf8") : null;

  for (const path of files) {
    const file = relative(root, path);
    if (VENDORED.some((v) => file.startsWith(v)) && !LOCAL.test(file)) continue;
    if (file === PLANNED || BINARY.test(file)) continue;
    const isDoc = file.endsWith(".md");
    const seen = new Set<string>();
    readFileSync(path, "utf8").split("\n").forEach((text, index) => {
      const add = (message: string) => {
        const key = `${index}:${message}`;
        if (!seen.has(key)) problems.push({ file, line: index + 1, message });
        seen.add(key);
      };
      for (const [word] of text.matchAll(FORBIDDEN)) add(`forbidden word: ${word}`);
      if (!isDoc) return;
      for (const match of [...text.matchAll(PATH), ...text.matchAll(SCRIPT_FILE)]) {
        const raw = match[1] ?? "";
        const target = clean(raw);
        if (EXAMPLE.test(raw) || existsSync(join(root, target))) continue;
        if (!planned.some((p) => target === p || target.startsWith(p.endsWith("/") ? p : `${p}/`) || `${target}/` === p)) add(`path not found: ${target}`);
      }
      for (const [, cwd, name] of text.matchAll(PACKAGE_SCRIPT)) {
        if (cwd && (EXAMPLE.test(cwd) || planned.includes(`${cwd}/package.json`))) continue;
        if (name && !packageScripts(root, cwd).has(name)) add(`package script not found: ${name}`);
      }
      // lib.rs names each re-exported type; every other name is a module file or folder.
      if (lib !== null) {
        for (const [, name = ""] of text.matchAll(PLATFORM)) {
          const known = /^[A-Z]/.test(name)
            ? new RegExp(`\\b${name}\\b`).test(lib)
            : existsSync(join(platform, `${name}.rs`)) || existsSync(join(platform, name));
          if (!known) add(`platform module not found: ${name}`);
        }
      }
      for (const [, name] of text.matchAll(SKILL)) if (name && !skills.includes(name)) add(`skill not found: ${name}`);
    });
  }
  for (const path of planned) {
    if (existsSync(join(root, path))) problems.push({ file: PLANNED, line: 1, message: `planned path exists now, remove it: ${path}` });
  }
  const agents = readFileSync(join(root, "AGENTS.md"), "utf8");
  for (const name of skills) if (!agents.includes(`\`${name}\``)) problems.push({ file: "AGENTS.md", line: 1, message: `skill not listed: ${name}` });
  if (skills.length !== options.skills) problems.push({ file: "AGENTS.md", line: 1, message: `expected ${options.skills} skills, found ${skills.length}` });
  return problems;
}

if (import.meta.main) {
  const problems = checkAgentRefs(join(import.meta.dir, ".."));
  for (const p of problems) console.error(`${p.file}:${p.line} ${p.message}`);
  if (problems.length > 0) {
    console.error(`check-agent-refs: ${problems.length} problem(s)`);
    process.exit(1);
  }
  console.log("check-agent-refs: ok");
}
