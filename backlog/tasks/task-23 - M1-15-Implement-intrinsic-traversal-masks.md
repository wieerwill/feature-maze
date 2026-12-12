---
id: TASK-23
title: M1-15 - Implement intrinsic traversal masks
status: Done
assignee:
  - '@codex'
created_date: '2026-12-11T22:10:16Z'
updated_date: '2026-12-12T09:24:38Z'
labels:
  - seed-M1-15
  - priority-P0
  - owner-agent
  - W-02
  - L-02
milestone: m-1
dependencies:
  - TASK-22
documentation:
  - requirements.md
  - README.md
modified_files:
  - src/world/level.rs
  - src/player/mod.rs
  - README.md
priority: high
type: task
ordinal: 22000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M1-15
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M1-06
Requirement references: W-02, L-02

Implementation steps:
- Treat WitchOnly and DruidOnly as identity-based body permissions.
- keep projectile blocking separate.
- ensure forbidden route cannot be entered through corners.

Requirement context:
- `W-02` (P0/C): Witch can traverse chasm areas that Druid cannot; Druid can traverse tunnel areas that Witch cannot. These are intrinsic identity permissions, not swapped spell slots.
- `L-02` (P0/C): Split routes must place each character on its appropriate side using identity-exclusive terrain; allow return south to switch sides when needed.

Verification / expected evidence: Four character/terrain combinations plus corner cases.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Witch crosses chasm only.
- [x] #2 Druid crosses tunnel only.
- [x] #3 permissions unaffected by ability change.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Include authored WitchOnly and DruidOnly rectangles in active traversal geometry.
2. Apply each traversal mask during the existing bounded player-body sweep using immutable CharacterKind; keep projectile blocking separate.
3. Test all four character/terrain combinations plus diagonal corner entry and ability-change invariance, then run all required Nix checks.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Acceptance evidence: #1 traversal test verifies Witch crosses WitchOnly and is blocked by DruidOnly. #2 the same four-case test verifies Druid crosses DruidOnly and is blocked by WitchOnly. #3 traversal resolution uses immutable PlayerIdentity.character; a movement test swaps the Witch ability slot and confirms the same forbidden crossing result, alongside existing identity/ability invariance tests. A diagonal forbidden-entry test confirms the body remains outside the region. Fixture geometry extraction contains both authored traversal masks. Verification passed: cargo fmt --all; cargo check --locked; cargo clippy --workspace --all-targets --all-features -- -D warnings; cargo test --workspace --locked (35 passed); just context; git diff --check. Manual interactive verification was unavailable because this environment has no capturable display; README documents the fixture procedure. An initial assertion did not cover all four rectangle edges; corrected it and the full sequence passed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Authored WitchOnly and DruidOnly regions now enter active collision geometry and block only the nonmatching immutable character identity during bounded player movement. Added four-way permission, corner, ability-slot invariance, and fixture geometry tests. Required Nix checks passed (35 tests); interactive display verification remains unavailable in this environment.
<!-- SECTION:FINAL_SUMMARY:END -->
