---
id: TASK-45
title: M2-16 - Implement simultaneous goal detection
status: Done
assignee:
  - '@codex'
created_date: '2026-12-11T22:11:13Z'
updated_date: '2026-12-12T15:16:21Z'
labels:
  - seed-M2-16
  - priority-P0
  - owner-agent
  - L-06
  - U-04
milestone: m-2
dependencies:
  - TASK-34
  - TASK-27
documentation:
  - requirements.md
  - README.md
modified_files:
  - src/goal.rs
  - src/main.rs
  - README.md
priority: high
type: task
ordinal: 44000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M2-16
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M2-08
Requirement references: L-06, U-04

Implementation steps:
- Evaluate goal after gameplay updates.
- require both bodies in authored goal simultaneously.
- allow either to leave before completion.
- transition once to completion overlay.

Requirement context:
- `L-06` (P0/C): Goal completes only while both players simultaneously occupy goal field/gate. Either may leave before completion.
- `U-04` (P0/D): Minimal completion overlay for first level; debug reset available in development.

Verification / expected evidence: Goal entry/exit and repeated update tests.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Single entry or sequential nonoverlap never completes.
- [x] #2 simultaneous occupancy completes once.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Inspect goal object bounds, player body geometry, gameplay set ordering, and completion-state UI patterns.
2. Evaluate the authored goal after movement and ability updates; require positive AABB overlap from both stable player identities in the same update.
3. Request GameState::Complete once and show a minimal centered completion overlay on state entry.
4. Test single-player occupancy, sequential non-overlap, simultaneous overlap, and one-time overlay creation; document a manual goal check and run required Nix checks.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented goal evaluation in the ordered GoalEvaluation phase using positive AABB overlap between each stable player identity and the authored goal bounds. Completion requests GameState::Complete; its entry spawns one centered overlay and its exit removes it. README documents the manual goal walkthrough.

Verification: cargo fmt --all, cargo check, cargo clippy --workspace --all-targets --all-features -- -D warnings, cargo test --workspace (123 passed), just context, and git diff --check. Integration coverage confirms single occupancy and sequential visits remain active, simultaneous overlap completes, and repeated updates keep one overlay. Manual visual gameplay review was not run.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Both acceptance criteria are implemented and checked. Goal completion requires both player body AABBs to overlap the authored goal during the same gameplay update. State transition creates one centered completion overlay; tests cover staggered entry, simultaneous occupancy, edge-only contact, and one-time overlay creation. All required Nix checks passed. The manual walkthrough is documented in README; visual review remains for the M2 gate.
<!-- SECTION:FINAL_SUMMARY:END -->
