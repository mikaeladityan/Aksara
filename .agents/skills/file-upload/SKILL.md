---
name: file-upload
description: 'Upload, show, and delete files end to end, backend and frontend: body limit, content check, image re-encode, private S3 bucket, signed URL, drop zone, progress. Use for a question image, logo, photo, or document upload — "upload gambar soal", "lampiran", "file terlalu besar".'
---

# File and Document Upload

Files live in a private S3-compatible bucket. The database holds the metadata and a random key. The browser
reads a file through a short-lived signed URL. Decision: ADR 0013.

**State on 2026-12-30:** no upload exists in this repo, and the storage adapter is not built. The
first upload builds this pattern and becomes the example. Fix this skill when the code differs.

A CSV import uses this skill for the file only; the rows belong to `import-pipeline`.

## Contract

- One place for the limits: maximum bytes, allowed kinds, maximum number of files. The API tells the
  frontend the limits, or the DTO docs hold them; do not invent a second number.
- Answer: id, original name, kind, size, created time. Never the storage key.
- Errors: 413 too large, 422 `unsupported_file`, 404 other Tenant, 409 when the owner record is closed.
- `Idempotency-Key` when the upload creates a record that must not appear twice (S11).

## Backend

Order: permission and owner scope → size → content check → `put` → one transaction (lock the owner, check
again, insert, audit) → on an error, `delete` the object.

| Point | Rule |
|---|---|
| The upload route has its own body limit | S06 |
| The kind comes from the first bytes, never from the name or the client type | S19 |
| Decode and re-encode an image in `spawn_blocking`, with a pixel limit; drop its metadata | C01, S22 |
| Refuse SVG and HTML, unless a renderer turns them into a bitmap | S19 |
| Key: `<tenant>/<uuid v7>.<ext>` | S19 |
| Download: check the owner, then sign a URL of a few minutes; `Content-Disposition` with an encoded name | S05, S19 |
| Replace or delete: change the row, then remove the object through the outbox | J02, D11 |

No storage call inside a database transaction: it would hold a connection during a network wait.

## Frontend

- Drop zone plus a "Pilih file" button that opens a hidden file input (DS-N03).
- Check size and kind before the upload. This is UX only; the API decides.
- The BFF limits the body size and streams the file. It does not read it into memory.
- States: empty, chosen, wrong file, uploading (button disabled), done, failed. A failed upload keeps the
  chosen file; a retry sends the same `Idempotency-Key`.
- Every image has an alternative text. For a question image, the author writes it.
- The CSP allows the storage origin in `img-src` only.

## Tests

- HTML bytes with a `.png` name → 422 and no object; over the limit → 413; a huge pixel size → 422.
- Database error after `put` → the object is deleted. Other Tenant → 404 for read, replace, and delete.
- The key never holds the original name. No answer holds the key.
- Frontend: wrong kind, too large, retry with the same key, keyboard only.
