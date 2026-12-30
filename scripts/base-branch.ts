/** The ref a branch is compared with: `origin/main` when a remote has it, else the local `main`. */
export function baseRef(cwd: string): string {
  const run = Bun.spawnSync(["git", "show-ref", "--verify", "--quiet", "refs/remotes/origin/main"], { cwd });
  return run.exitCode === 0 ? "origin/main" : "main";
}
