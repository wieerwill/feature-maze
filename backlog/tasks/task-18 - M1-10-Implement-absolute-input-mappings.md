---
id: TASK-18
title: M1-10 - Implement absolute input mappings
status: Done
assignee:
  - '@codex'
created_date: '2026-12-11T22:10:04Z'
updated_date: '2026-12-12T08:04:14Z'
labels:
  - seed-M1-10
  - priority-P0
  - owner-agent
  - F-04
  - F-10
  - I-05
milestone: m-1
dependencies:
  - TASK-16
  - TASK-17
documentation:
  - requirements.md
  - README.md
modified_files:
  - src/input/mapping.rs
  - src/input/actions.rs
  - src/input/mod.rs
  - README.md
priority: high
type: task
ordinal: 17000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M1-10
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M1-04
Requirement references: F-04, F-10, I-05

Implementation steps:
- Implement identity, X/Y inversion, 90/180/270 rotations and cast/interact permutation.
- use explicit coordinate convention.
- replace rather than compose mappings.

Requirement context:
- `F-04` (P0/C): Movement mappings are absolute relative to standard controls, not accumulated. Standard controls can be restored.
- `F-10` (P0/D): Initial transformations: identity, invert X/Y, rotations 90/180/270; cast/interact exchange; current ability-slot exchange.
- `I-05` (P0/C): Cast and interact are separate semantic actions; their physical button positions may change. Players only execute their own character's actions.

Verification / expected evidence: Exhaustive transform and button permutation tests.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 All cardinal and diagonal transforms correct.
- [x] #2 repeated same rotation unchanged.
- [x] #3 identity restores standard controls.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add per-player absolute movement and cast/interact mappings with identity defaults and explicit +Y north rotation formulas.\n2. Apply movement mappings between raw sampling and semantic movement, and apply button permutation before buffered actions are exposed.\n3. Add exhaustive cardinal/diagonal transform, replacement, identity-reset, and action-swap tests; run required Nix checks.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Verification: all three acceptance criteria have exhaustive vector evidence. Eight cardinal/diagonal vectors were checked against identity, X/Y inversion, and 90/180/270-degree transforms under +Y-north coordinates. Repeated Rotate90 assignment leaves the result unchanged; Identity restores standard movement. Tests also cover independent per-player mappings and Cast/Interact swap/restoration. Required Nix formatting, check, clippy with -D warnings, workspace tests (26 passed), context refresh, and diff check passed. Physical input behavior remains unverified on hardware.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added per-player absolute movement transforms (identity, X/Y inversion, 90/180/270-degree rotation) and Cast/Interact binding swap. Movement mapping runs after raw sampling in the explicit InputMapping schedule set; action mapping is applied before buffered semantic edges are exposed. Same-category updates replace prior values, and identity/standard settings restore default controls. Exhaustive cardinal/diagonal tests and 26 total workspace tests pass with all required Nix checks. Physical hardware remains unverified.
<!-- SECTION:FINAL_SUMMARY:END -->
