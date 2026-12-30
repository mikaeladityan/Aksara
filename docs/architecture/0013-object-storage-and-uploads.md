# 0013 Object storage and uploads

Status: Accepted 2026-12-30. Not implemented yet.

## Context

Question images and imports need file storage. S19 requires private storage, random names, and
short-lived signed URLs.

## Decision

- A private S3-compatible bucket behind one trait in `crates/platform`: `put`, `delete`, `presign_get`. The S3
  variant signs with `rusty-s3`. An in-memory fake serves the service tests.
- The app starts without a storage server in development. The adapter tests need one (versitygw).
- A read answers with a presigned GET URL. The signing time is rounded to the hour, so a browser can cache it.
- The API checks a file by its content, never by its name or the browser's type. It re-encodes images.
- Upload routes have their own body limit, apart from the global limit.
- A replace or a delete removes the old object through the outbox (J02).

## Consequences

- A storage outage longer than the retry window leaves an orphan object. Its key is in the log.
- The CSP adds the storage origin to `img-src` only.

## Revisit when

- A file is larger than a few MiB: use a direct browser upload with a presigned PUT.
- The production provider is chosen: check path style, presigned GET, and the delete of a missing key.
