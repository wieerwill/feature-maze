---
id: TASK-15
title: M1-07 - Implement device lobby and join
status: Done
assignee:
  - '@codex'
created_date: '2026-12-11T22:09:57Z'
updated_date: '2026-12-12T07:54:02Z'
labels:
  - seed-M1-07
  - priority-P0
  - owner-agent
  - I-01
  - I-02
  - I-03
  - I-07
milestone: m-1
dependencies:
  - TASK-10
documentation:
  - requirements.md
  - README.md
modified_files:
  - src/main.rs
  - src/input/mod.rs
  - src/input/lobby.rs
  - README.md
priority: high
type: task
ordinal: 14000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M1-07
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M1-03
Requirement references: I-01, I-02, I-03, I-07

Implementation steps:
- Support explicit two-gamepad, mixed and two-keyboard modes.
- first joined controller Witch, second Druid.
- mixed keyboard Druid.
- reject duplicate device assignment.
- show readiness.

Requirement context:
- `I-01` (P0/C): Exactly two local players: Witch and Druid. Character identity remains stable in the world. Controller-to-character binding never swaps.
- `I-02` (P0/C): Join by button press; first controller Witch, second Druid. Support Xbox and other controllers through generic gamepad input.
- `I-03` (P0/C): Supported configurations only: two gamepads, one gamepad plus keyboard, or two players on one keyboard. No network multiplayer.
- `I-07` (P0/D): Explicit lobby mode selection; mixed mode gamepad Witch, keyboard Druid. Keyboard F/G and K/L for cast/interact; gamepad South/East (Xbox A/B).

Verification / expected evidence: Simulated join sequences and lobby screenshots.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Only supported modes start.
- [x] #2 Space requires two ready slots.
- [x] #3 connection order does not override join order.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Define explicit lobby mode and stable PlayerId-to-device slots using Bevy input APIs already available.\n2. Implement join-order controller assignment, mixed-mode keyboard Druid assignment, duplicate rejection, and readiness-gated Space start.\n3. Add deterministic simulated join tests for all supported modes and preserve hardware checks as unverified, then run required Nix checks.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Verification: all three acceptance criteria have automated evidence. Tests cover each supported mode, readiness after assignment, Space rejection until both slots are ready, join-button order independent of entity creation/connection order, and duplicate/full-slot rejection. Lobby UI reports mode, slot readiness, join instructions, and start readiness. README documents keys 1/2/3, South to join, and Space to start. Required Nix formatting, check, clippy with -D warnings, workspace tests (16 passed), context refresh, and diff check passed. Physical Xbox/other-controller behavior and screenshot review were not performed; hardware remains unverified.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Implemented an explicit lobby with supported two-gamepad, mixed gamepad/keyboard, and two-keyboard modes. Gamepads claim Witch/Druid slots by South-button join order; mixed and keyboard controls map to stable character slots. Duplicate devices are ignored, readiness is visible, and Space requests Loading only when both slots are ready. Added simulated mode/join/start tests and documented the controls. All 16 workspace tests and required Nix checks passed. Physical controller behavior remains unverified.
<!-- SECTION:FINAL_SUMMARY:END -->
