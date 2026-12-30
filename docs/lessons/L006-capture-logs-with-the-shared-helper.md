# L006 — A log test can miss lines, or prove nothing, when tests run in parallel

Date: 2026-12-30 · Area: backend · Source: execution · Status: active
Keywords: tracing, log, flaky, parallel, secret, test

## Symptom

`each_request_leaves_one_line_with_route_status_and_time` failed in a full run: one of two log lines was missing. It passed alone.

## Cause

`tracing` keeps one interest per callsite for all threads. Another test can turn a callsite off while no subscriber is alive. A test that looks for a secret then finds nothing and passes.

## Rule

Capture logs in a test with capture_logs of platform::test_support, and assert that the capture is not empty.

## Guard

`capture_logs` keeps every callsite open, and the secret tests assert that the capture holds text.

## Evidence

`crates/platform/src/test_support.rs`, commit `f1d52c7`; four full runs of the HTTP tests in a row are green.
