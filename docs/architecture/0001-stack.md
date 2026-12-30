# 0001 Stack and repo shape

Status: Accepted 2026-12-30

## Context

Aksara is a multi-tenant SaaS for computer-based tests (`docs/product-context.md`). It needs one typed
contract between a backend and several web apps. The owner chose Rust and Svelte.

## Decision

- One Turborepo monorepo. Bun for JavaScript, Cargo for Rust. No Docker for local work.
- `apps/core-api`: Rust, Axum, sqlx, utoipa. A modular monolith by feature. `crates/platform` holds the
  parts that know no business module.
- Web apps: Svelte 5 and SvelteKit 3 with `adapter-node` on Bun. Each app is a BFF: only SvelteKit
  server code calls the API, and the browser never holds a token.
- The contract flows one way: Rust DTO → `openapi.json` → `packages/api-client` → Svelte.
- PostgreSQL is the only system of record. sqlx owns the migrations.

## Consequences

- A contract change regenerates `openapi.json` and must pass the frontend type check.
- `openapi-typescript` 7 needs the TypeScript 5 or 6 API. Only `packages/api-client` carries it.
- SvelteKit remote functions stay out while they are experimental.

## Revisit when

- Remote functions become stable, or `svelte-adapter-bun` supports SvelteKit 3.
- The build is slow enough to split a module into its own crate.
