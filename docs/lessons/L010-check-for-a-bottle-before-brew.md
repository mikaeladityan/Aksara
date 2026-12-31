# L010 — brew install compiled LLVM, Rust, and Node for one small tool

Date: 2026-12-31 · Area: tooling · Source: execution · Status: active
Keywords: homebrew, brew, install, disk, mailpit

## Symptom

`brew install mailpit` ran for 7 minutes, built CMake from source, and planned LLVM, Rust, and Node. The disk had 9 GB free.

## Cause

Homebrew has no ready package for an Intel Mac any more, so it builds each dependency. Nobody looked at the list before the start.

## Rule

Run brew install --dry-run first. When it lists a compiler or a runtime, take the checked release binary.

## Guard

`AGENTS.md` → Local setup names the release binary of Mailpit.

## Evidence

Portal auth, 2026-12-31. The build was stopped, and the release binary with its checksum took seconds.
