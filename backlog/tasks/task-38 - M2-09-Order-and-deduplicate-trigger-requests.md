---
id: TASK-38
title: M2-09 - Order and deduplicate trigger requests
status: Done
assignee:
  - '@codex'
created_date: '2026-12-11T22:10:55Z'
updated_date: '2026-12-12T14:05:45Z'
labels:
  - seed-M2-09
  - priority-P0
  - owner-agent
  - F-11
  - F-01
milestone: m-2
dependencies:
  - TASK-37
documentation:
  - requirements.md
  - README.md
modified_files:
  - src/features.rs
  - src/model.rs
  - README.md
priority: high
type: task
ordinal: 37000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M2-09
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M2-03
Requirement references: F-11, F-01

Implementation steps:
- Collect trigger requests before applying.
- deduplicate same stable object ID.
- sort distinct requests deterministically.
- document conflict behavior and commit order.

Requirement context:
- `F-11` (P0/D): Atomic both-player transaction; stable trigger-ID order for simultaneous distinct features; deduplicate same trigger.
- `F-01` (P0/C): Features are predefined by level design, not random. Reproducibility enables puzzle design and testing.

Verification / expected evidence: Reverse input order and compare resulting state/event sequence.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Both players touching same trigger produce one transaction.
- [x] #2 distinct same-tick requests replay identically.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Sort pending requests by stable trigger ID and collapse duplicate requests for the same trigger and feature.
2. If one trigger ID arrives with conflicting feature IDs in the same tick, skip that trigger; apply valid distinct triggers once in ascending stable ID order.
3. Add regressions for duplicate contact, reversed request order, conflict rejection, and resulting notification/state order.
4. Document commit and conflict behavior, then run the required Nix checks.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Pending requests are normalized before application: identical trigger/feature requests coalesce, requests sort by stable trigger ID (level ID then object ID), and a trigger with conflicting feature IDs is skipped. README documents this commit order and conflict rule. Regression coverage verifies a duplicate swap commits once, reversing distinct requests produces identical final mappings/slots and event order, and conflicts produce no transaction. Verification: cargo fmt --all, cargo check, cargo clippy --workspace --all-targets --all-features -- -D warnings, cargo test --workspace (94 passed), just context, and git diff --check.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Feature requests now deduplicate by stable trigger ID and commit in ascending level/object order. Identical duplicates apply once; conflicting feature IDs for one trigger are skipped. README records the rule. Verified with required formatting, check, strict Clippy, 94 workspace tests, context refresh, and diff check.
<!-- SECTION:FINAL_SUMMARY:END -->
