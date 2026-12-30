# Dependencies, Lints, and Build Config

The files are the source. Read them before you change them: root `Cargo.toml` (versions, lints, profiles),
`clippy.toml`, `rustfmt.toml`, `deny.toml`, `rust-toolchain.toml`, `turbo.json`, `apps/core-api/package.json`.
This page holds only the decisions behind them.

- **New crate (G15):** first check that no crate in the tree does the job. Add it to
  `[workspace.dependencies]` with a comment that gives the reason, turn off default features when they pull
  more than you use, then write `xxx.workspace = true` in the crate. Run `cargo deny check`. Read the
  documentation of the version that you add, not of an older one.
- **Toolchain:** channel `stable` without a pin. Before a push, `branch-finish` §5 runs
  `bun scripts/check-rust-stable.ts`. After an update, run `cargo clean` and fix new lints; never drop a rule.
- **Edition 2024, no `rust-version`:** resolver 3 then picks versions for the installed compiler.
- **Lints** enforce most of the G and C rules. `clippy.toml` allows `unwrap` in `#[test]` functions and
  `#[cfg(test)]` items only. A helper of `tests/it` needs `#![expect(clippy::unwrap_used, reason = "…")]`
  (G05).
- **Profiles:** `argon2`, `blake2`, and `password-hash` build with `opt-level = 3` in development, so the
  tests keep the production parameters and stay fast. Debug info of dependencies is off.
- **`cargo deny`:** an ignored advisory needs a reason with a review date. A new license needs the owner's
  approval.
- **Bun and Turbo** wrap Cargo through the scripts of `apps/core-api/package.json`. Turbo does not cache
  Rust builds; Cargo does.
