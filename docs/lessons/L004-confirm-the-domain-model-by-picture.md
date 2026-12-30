# L004 — The owner saw the wrong data model only on the finished screens

Date: 2026-12-30 · Area: process · Source: user · Status: active
Keywords: discovery, data model, rbac, organization, division, position, role

## Symptom

The owner rejected the Division and Position model after the API, the screens, and two reviews were finished. The structure lacked a tree, a rank, and a shared level list.

## Cause

The discovery asked about keys and rules, and the ERD stayed in the technical documents. The owner never saw the entities with real names in them.

## Rule

Before the Ready stop, show the owner the entities and one filled example in business words.

## Guard

`feature-discovery` step 7 asks for the filled example and cites L004.

## Evidence

`docs/architecture/0020-internal-organization.md`; the first model is in commit `22f9a14`.
