# `app.rs` and `state.rs` — Router, Global Layers, AppState

Source: `apps/core-api/src/app.rs` and `apps/core-api/src/state.rs`. Copy the pattern from there.

## Add a module

1. Declare it in `apps/core-api/src/modules/mod.rs` (a domain module) or
   `apps/core-api/src/modules/admin/mod.rs` (an identity module).
2. Add one `.nest(..)` in `router()`: `/admin` for Admin modules, `/portal` for Portal modules. A domain
   module has no router.
   Register a route only with a working handler and its test (flow §6.2).
3. Add the service to `AppState` and construct it in `AppState::new`, after the services it calls
   (A03, A06).
4. An enum that no DTO references goes into `components(schemas(..))` of `ApiDoc`.

`#[derive(FromRef)]` generates `FromRef<AppState>` for each field type. Two fields of the same type
break it; wrap one in a named type.

## Global layers

The last `.layer` call is the outermost. Keep tracing outermost and authentication innermost.

- **Body limit:** `DefaultBodyLimit` binds only the body extractors. `RequestBodyLimitLayer` also
  stops a body that no extractor reads. Use both, with the same value.
- **Request log:** `platform::access_log` writes one line per request: route pattern, status, `latency_ms`. 401, 403,
  429, and 5xx are WARN. Probes write nothing.
- **Panics:** `CatchPanicLayer` turns a panic into a 500 `internal`. The hook of `init_tracing` logs the place and
  leaves the message out: the default hook prints it to stderr.
- **Fallbacks:** an unknown path is 404 `not_found` and a wrong method is 405
  `method_not_allowed`, both in `ErrorBody` (H05). `body_limit_error_body` rewrites the plain-text
  413 of the limit layer. Tests: `apps/core-api/tests/it/health.rs` and
  `apps/core-api/tests/it/middleware.rs`.
- **Timeout:** a middleware, not `TimeoutLayer`, so a slow handler returns the error body. Slow-client
  protection belongs to the reverse proxy.
- **Stop:** `platform::serve` lets running requests finish and cuts the rest after `STOP_LIMIT` (40 seconds). The
  supervisor must wait longer than that before it kills the process.
- **Readiness:** `/health/ready` checks Postgres and Redis with one cached result per second, so a
  probe flood cannot use up the pool. `/health` checks nothing.

Module layers go in the module's `routes.rs`. Exception: a larger body limit. The global limit layer
rejects a larger body before a route layer runs. An upload router is therefore merged after the
global limit layers, with its own timeout and limits (ADR 0013).
