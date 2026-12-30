import { afterEach, expect, test } from "bun:test";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { baseRef } from "./base-branch";

const roots: string[] = [];
afterEach(() => roots.splice(0).forEach((root) => rmSync(root, { recursive: true, force: true })));

function repo(): { root: string; git: (...args: string[]) => void } {
  const root = mkdtempSync(join(tmpdir(), "base-branch-"));
  roots.push(root);
  const git = (...args: string[]) => {
    const run = Bun.spawnSync(["git", "-c", "user.name=t", "-c", "user.email=t@example.invalid", ...args], { cwd: root, stderr: "pipe" });
    if (run.exitCode !== 0) throw new Error(run.stderr.toString());
  };
  git("init", "-q", "-b", "main");
  git("commit", "-q", "--allow-empty", "-m", "chore: base");
  return { root, git };
}

test("uses the local main while the repository has no remote", () => {
  expect(baseRef(repo().root)).toBe("main");
});

test("uses origin/main when that ref exists", () => {
  const { root, git } = repo();
  git("update-ref", "refs/remotes/origin/main", "HEAD");
  expect(baseRef(root)).toBe("origin/main");
});

test("a local branch named origin/main does not count as the remote", () => {
  const { root, git } = repo();
  git("branch", "origin/main");
  expect(baseRef(root)).toBe("main");
});
