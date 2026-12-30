import { describe, expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { checkAgentRefs } from "./check-agent-refs";

function repo(files: Record<string, string>): string {
  const root = mkdtempSync(join(tmpdir(), "agent-refs-"));
  const base = {
    "package.json": JSON.stringify({ scripts: { check: "turbo run check" } }),
    ".agents/skills/backend-verify/SKILL.md": "---\nname: backend-verify\n---\n",
    "AGENTS.md": "`backend-verify`",
  };
  for (const [path, text] of Object.entries({ ...base, ...files })) {
    mkdirSync(dirname(join(root, path)), { recursive: true });
    writeFileSync(join(root, path), text);
  }
  return root;
}
const check = (files: Record<string, string>, skills = 1) =>
  checkAgentRefs(repo(files), { skills }).map((p) => `${p.file}:${p.line} ${p.message}`);

describe("check-agent-refs", () => {
  test("a clean repo has no problem", () => {
    expect(check({ "docs/a.md": "Read `AGENTS.md` and run `bun run check`." })).toEqual([]);
  });
  test("a path that does not exist is a problem", () => {
    expect(check({ "docs/a.md": "x\nSee `docs/missing.md`." })).toEqual([
      "docs/a.md:2 path not found: docs/missing.md",
    ]);
  });
  test("the bytes of an image are not text", () => {
    const word = ["klin", "ik"].join("");
    expect(check({ "docs/a.png": `PNG ${word}` })).toEqual([]);
    expect(check({ "docs/a.md": word })).toHaveLength(1);
  });
  test("a route outside the two identity groups is a problem", () => {
    const route = ["/api", "v1"].join("/");
    expect(check({ "docs/a.md": `POST ${route}/orders` })).toEqual([`docs/a.md:1 forbidden word: ${route}`]);
  });
  test("a line suffix, a section, and a trailing slash still name the path", () => {
    expect(check({ "docs/a.md": "`docs/a.md:12` `docs/a.md` `docs/`" })).toEqual([]);
  });
  test("placeholders and globs are examples, not paths", () => {
    expect(check({ "docs/a.md": "`docs/modules/<module>/` `apps/*/x` `docs/{a,b}.md`" })).toEqual([]);
  });
  test("a planned path passes until it exists", () => {
    const planned = JSON.stringify({ paths: ["apps/admin-web/src/lib/"] });
    const doc = { "docs/a.md": "`apps/admin-web/src/lib/server/`", "scripts/planned-paths.json": planned };
    expect(check(doc)).toEqual([]);
    expect(check({ ...doc, "apps/admin-web/src/lib/server/x.ts": "" })).toEqual([
      "scripts/planned-paths.json:1 planned path exists now, remove it: apps/admin-web/src/lib/",
    ]);
  });
  test("an unknown package script is a problem", () => {
    expect(check({ "docs/a.md": "```bash\nbun run nope\n```" })).toEqual([
      "docs/a.md:2 package script not found: nope",
    ]);
  });
  test("--cwd reads the scripts of that package", () => {
    const pkg = { "apps/core-api/package.json": JSON.stringify({ scripts: { migrate: "x" } }) };
    expect(check({ ...pkg, "docs/a.md": "bun run --cwd apps/core-api migrate" })).toEqual([]);
    expect(check({ ...pkg, "docs/a.md": "bun run --cwd apps/core-api nope" })).toEqual([
      "docs/a.md:1 package script not found: nope",
    ]);
  });
  test("a script file that does not exist is a problem", () => {
    expect(check({ "docs/a.md": "bun scripts/nope.ts --x" })).toEqual([
      "docs/a.md:1 path not found: scripts/nope.ts",
    ]);
  });
  test("an unknown skill name is a problem", () => {
    expect(check({ "docs/a.md": "Load `frontend-nope`." })).toEqual(["docs/a.md:1 skill not found: frontend-nope"]);
  });
  test("a skill that AGENTS.md does not list, and a wrong count, are problems", () => {
    const files = { ".agents/skills/bug-fix/SKILL.md": "" };
    expect(check(files, 3)).toEqual([
      "AGENTS.md:1 skill not listed: bug-fix",
      "AGENTS.md:1 expected 3 skills, found 2",
    ]);
  });
  test("leftovers of another project are problems, lesson ids are not", () => {
    const word = ["klin", "ik"].join("");
    expect(check({ "docs/a.md": `x ${word}\nrule (L012)` })).toEqual([`docs/a.md:1 forbidden word: ${word}`]);
  });
  test("the upstream text of a vendored skill is not checked, the local files in it are", () => {
    const files = {
      "AGENTS.md": "`backend-verify` `sap-fiori` `lessons-learned`",
      ".agents/skills/sap-fiori/SKILL.md": "`docs/missing.md`",
      ".agents/skills/sap-fiori/references/project-adapter.md": "`docs/missing.md`",
      ".agents/skills/sap-fiori/SOURCE.md": "`docs/missing.md`",
      ".agents/skills/lessons-learned/SKILL.md": "`docs/missing.md`",
      "docs/lessons/lessons.mjs": ["klin", "ik"].join(""),
      "docs/lessons/L001-x.md": "`docs/missing.md`",
    };
    expect(check(files, 3).sort()).toEqual([
      ".agents/skills/sap-fiori/SOURCE.md:1 path not found: docs/missing.md",
      ".agents/skills/sap-fiori/references/project-adapter.md:1 path not found: docs/missing.md",
      "docs/lessons/L001-x.md:1 path not found: docs/missing.md",
    ]);
  });
  test("a platform module that does not exist is a problem", () => {
    const code = { "crates/platform/src/db.rs": "", "crates/platform/src/auth/mod.rs": "", "crates/platform/src/lib.rs": "pub use extract::ValidatedJson;" };
    expect(check({ ...code, "docs/a.md": "`platform::db::app_error` `platform::auth` `platform::ValidatedJson` `platform::<name>`" })).toEqual([]);
    expect(check({ ...code, "docs/a.md": "Use `platform::money::Money`." })).toEqual(["docs/a.md:1 platform module not found: money"]);
    expect(check({ "docs/a.md": "`platform::money`" })).toEqual([]);
  });
});
