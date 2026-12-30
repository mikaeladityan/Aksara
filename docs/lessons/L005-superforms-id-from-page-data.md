# L005 — A form that starts from a record showed empty fields in the running app

Date: 2026-12-30 · Area: frontend · Source: verify · Status: active
Keywords: superforms, form, id, page data, empty, frontend

## Symptom

`each_request_leaves_one_line_with_route_status_and_time` failed in a full run: one of two log lines was missing. It passed alone.

## Cause

`tracing` caches one interest per callsite for all threads. A test that registers a callsite while no subscriber is alive can turn it off for a test with `set_default`. A test that looks for a secret then finds nothing and passes.

## Rule

Give a Superforms form that starts from a record its own id, and let the action take the posted id.

## Guard

`capture_logs` in `crates/platform/src/test_support.rs` keeps every callsite open. The secret tests assert that the capture holds text.

## Evidence

`crates/platform/src/test_support.rs`; four full runs of the HTTP tests in a row are green.
