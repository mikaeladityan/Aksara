import { expect, test } from "bun:test";
import { existsSync, mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { checkSubject } from "./check-commit-msg";

test("a Conventional Commits subject passes", () => {
    expect(checkSubject("docs(workflow): remove git hooks")).toBeNull();
    expect(checkSubject("feat(orders)!: T4 add cancel service")).toBeNull();
});

test("merge and revert subjects are skipped", () => {
    expect(checkSubject("Merge pull request #7 from a/b")).toBeNull();
    expect(checkSubject("Revert \"feat: x\"")).toBeNull();
});

test("a subject without a known type fails", () => {
    expect(checkSubject("update stuff")).not.toBeNull();
    expect(checkSubject("feature(x): y")).not.toBeNull();
});

test("a range that is a git option is refused and writes no file", () => {
    const out = join(mkdtempSync(join(tmpdir(), "commit-msg-")), "x");
    const run = Bun.spawnSync(["bun", join(import.meta.dir, "check-commit-msg.ts"), "--range", `--output=${out}`]);
    expect(run.exitCode).toBe(1);
    expect(existsSync(out)).toBe(false);
});
