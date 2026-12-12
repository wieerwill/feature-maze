---
id: TASK-16
title: M1-08 - Sample raw movement inputs
status: Done
assignee:
  - '@codex'
created_date: '2026-12-11T22:09:59Z'
updated_date: '2026-12-12T07:57:30Z'
labels:
  - seed-M1-08
  - priority-P0
  - owner-agent
  - I-04
  - I-08
milestone: m-1
dependencies:
  - TASK-15
documentation:
  - requirements.md
  - README.md
modified_files:
  - src/input/movement.rs
  - src/input/mod.rs
  - README.md
priority: high
type: task
ordinal: 15000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M1-08
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M1-04
Requirement references: I-04, I-08

Implementation steps:
- Read left stick, D-pad and WASD/arrows.
- apply deadzone and deterministic stick/D-pad arbitration.
- preserve analog magnitude and normalize diagonals.

Requirement context:
- `I-04` (P0/C): Movement via left analog stick or D-pad, whichever is available; keyboard WASD and arrow keys. Diagonal movement allowed.
- `I-08` (P0/D): Deadzone, normalized diagonals, no doubled stick/D-pad input; explicit rejoin to same slot and neutral input before resuming. Never silently reassign devices.

Verification / expected evidence: Table-driven raw input tests.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 No doubled input.
- [x] #2 cardinal and diagonal maximum speed equal.
- [x] #3 independent slots.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add raw movement intent per stable PlayerId, sampled only from the device bound to that lobby slot while Playing.\n2. Implement WASD/arrows, left-stick deadzone with deterministic stick-over-D-pad arbitration, and unit-length diagonal normalization without adding device values together.\n3. Add table-driven filtering/normalization and independent-slot tests, then run required Nix checks.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Verification: all three criteria have table-driven evidence. Active stick wins over D-pad without summing values; sub-deadzone stick falls back to D-pad; analog magnitude below 1 is preserved; cardinal and diagonal maximum vectors have unit length; Witch and Druid sample independent keyboard bindings. Required Nix formatting, check, clippy with -D warnings, workspace tests (19 passed), context refresh, and diff check passed. Physical keyboard/gamepad calibration was not tested on hardware.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added per-PlayerId raw movement intent sampled only from the lobby-bound input device during Playing. Keyboard WASD/arrows, left-stick deadzone and magnitude preservation, stick-over-D-pad arbitration, and unit-length diagonal normalization are covered by table-driven tests. README documents arbitration. All 19 workspace tests and required Nix checks passed; physical-device tuning remains unverified.
<!-- SECTION:FINAL_SUMMARY:END -->
