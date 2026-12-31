# Aksara

Aksara is a multi-tenant SaaS platform for computer-based exams: campuses, schools, tutoring centers,
training institutions, and event committees prepare questions, register participants, run an exam, and
read the results. Product scope: [docs/product-context.md](docs/product-context.md).

**State on 2026-12-31:** Aksara Admin has sign-in with MFA, accounts, and the organization. Aksara Portal has registration, sign-in,
password reset, and Google; the Lembaga and the events come next. Status per module:
[docs/prd/README.md](docs/prd/README.md).

## Parts

| Path | What |
|---|---|
| `apps/core-api` | Rust API and worker (Axum, sqlx, PostgreSQL, Redis) |
| `apps/admin-web` | SvelteKit app of the Aksara team |
| `apps/portal-web` | SvelteKit app of the Portal users |
| `crates/platform` | Rust code shared by the services |
| `packages/ui`, `packages/web-core`, `packages/api-client` | shared frontend code |

Planned: an exam app and a separate exam API with its own database.

## Run it locally

You need Rust stable, Bun 1.4, PostgreSQL 18, and Redis 8 on the host. The commands, ports, and the first
account are in [AGENTS.md → Local setup](AGENTS.md#local-setup). Short form after the setup:

```bash
bun run dev     # API on 127.0.0.1:3100, worker, Admin web on http://localhost:5184, Portal web on http://localhost:5185
```

Environment variables: `.env.example` lists each key with its meaning; each web app has its own `.env.example`. Never commit `.env`.

## Check it

```bash
cargo test --workspace
bun run lint:web
bun turbo run check test build --filter=!core-api --concurrency=1
bun run check:refs && bun run check:workflow && bun test scripts ./.agents/skills
```

## Work on it

Every change follows [docs/ai-development-flow.md](docs/ai-development-flow.md). Agents start at
[AGENTS.md](AGENTS.md). Other entry points:

- [docs/architecture](docs/architecture/README.md): decision records
- [docs/modules](docs/modules/README.md): rules, data, API, and screens per module
- [docs/DESIGN.md](docs/DESIGN.md): UI rules and tokens
- [docs/team.md](docs/team.md): positions and hand-offs
- [POLICY.md](POLICY.md): contribution, merge, and security rules
