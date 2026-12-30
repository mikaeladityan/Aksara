# When and How to Split a Module into a Crate

Start with every module inside the single `core-api` crate. Split one module into
`crates/<feature>` only when at least one of these is true:

- Incremental builds are slow (roughly more than 10–15 seconds after changing one file).
- You need a hard guarantee of no dependency cycles or internal access (Cargo rejects
  cyclic crate dependencies; modules in one crate cannot get that guarantee).
- Another binary (worker, CLI) needs the module's logic.

If the module already follows A01–A05, the split is mechanical:

1. Create `crates/<feature>/Cargo.toml` with `xxx.workspace = true` dependencies and
   `[lints] workspace = true`. Add `"crates/*"` to the root `members` if it is not there yet.
2. Move the module folder. `mod.rs` becomes `lib.rs`. `pub(super)` items used across files become `pub(crate)`.
3. `AppError`, `ErrorBody`, the `Validated*` extractors, `Actor`, and `audit` already live in
   `crates/platform`. Alternative: keep the feature crate free of Axum and leave
   `handlers.rs` and `routes.rs` in `apps/core-api`.
4. Run `cargo sqlx prepare --workspace -- --all-targets --all-features` again and commit `.sqlx/`.
5. Run the full `backend-verify` gate.
