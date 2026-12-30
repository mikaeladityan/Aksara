#!/usr/bin/env bun
// Refuse a push when the local stable toolchain is behind the latest Rust stable release.
// rust-toolchain.toml follows `stable`, so CI always builds with the newest release.
// A stale local toolchain hides new Clippy lints and deprecations until CI fails.

export function findStaleStable(rustupCheckOutput: string): string[] {
    return rustupCheckOutput
        .split(/\r?\n/)
        .filter((line) => line.startsWith("stable-") && line.includes("update available"));
}

if (import.meta.main) {
    const result = Bun.spawnSync(["rustup", "check"], { stdout: "pipe", stderr: "pipe" });
    const output = result.stdout.toString();
    // rustup check exits 0 when up to date and 100 when an update exists; anything else is an error.
    if (result.exitCode !== 0 && result.exitCode !== 100) {
        console.error("Cannot run `rustup check`; refusing push.");
        console.error(result.stderr.toString());
        process.exit(1);
    }
    const stale = findStaleStable(output);
    if (stale.length) {
        for (const line of stale) console.error(line);
        console.error("Run `rustup update stable`, rerun backend-verify, then push again.");
        process.exit(1);
    }
}
