# Errors and Request Validation

Rules: E01–E05, H02, H03. Module error example: `../../backend-module/templates/02-error-dto.md`.

## `crates/platform/src/error.rs` — the only place that renders HTTP errors

`AppError` holds every HTTP error; `ErrorBody { code, message, details? }` is the body of each one.
Read the enum before you add a variant: most business errors fit an existing one.

- `code` is a stable value for the client. A new code is a contract change (H06): document it on
  `ErrorBody.code` and regenerate `openapi.json`.
- `message` is safe to show to the user (E04). Log the internal error once, at this boundary.
- `details` holds field errors: 422 `validation_failed`, or a business detail such as
  403 `permission_not_held` with path `permissions`. It never carries the submitted value.
- There is no `From<sqlx::Error> for AppError` on purpose (E02). A module maps its `Db` arm with
  `platform::db::app_error`: 503 for an exhausted pool, 504 for a statement timeout, else 500.

## `crates/platform/src/extract.rs` — the only input extractors (H02, H03)

Axum's own `Json`, `Path`, and `Query` render a rejection as plain text with the raw serde message.
`ValidatedJson`, `ValidatedPath`, and `ValidatedQuery` turn every rejection into `AppError`:

| Input | Response |
|---|---|
| Malformed JSON, wrong type, unknown field | 400 `bad_request` with a fixed message |
| Body over the limit | 413 `payload_too_large` |
| Bad path or query value | 400 with a fixed message |
| A `validator` rule fails | 422 `validation_failed` with `details` |

The log line of a rejected body carries the status only: the rejection text quotes the submitted
value (S03). A query struct derives `Validate` too; put range rules there, so the 422 names the field.
Write rule messages in Indonesian: the form shows them (FU08).

## `crates/platform/src/db.rs`

Holds the pool and session limits (S22) and the constraint helpers a module calls to turn a
violation into a business error (E03). Match on the constraint name when a table has more than one.
