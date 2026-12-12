---
id: TASK-17
title: M1-09 - Implement semantic action edges
status: Done
assignee:
  - '@codex'
created_date: '2026-12-11T22:10:02Z'
updated_date: '2026-12-12T08:00:40Z'
labels:
  - seed-M1-09
  - priority-P0
  - owner-agent
  - I-05
  - I-07
  - I-08
milestone: m-1
dependencies:
  - TASK-15
documentation:
  - requirements.md
  - README.md
modified_files:
  - src/input/actions.rs
  - src/input/mod.rs
  - README.md
priority: high
type: task
ordinal: 16000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M1-09
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M1-04
Requirement references: I-05, I-07, I-08

Implementation steps:
- Define Cast and Interact intent.
- use proposed F/G, K/L and South/East defaults.
- preserve fresh press across simulation ticks.
- consume each edge once.

Requirement context:
- `I-05` (P0/C): Cast and interact are separate semantic actions; their physical button positions may change. Players only execute their own character's actions.
- `I-07` (P0/D): Explicit lobby mode selection; mixed mode gamepad Witch, keyboard Druid. Keyboard F/G and K/L for cast/interact; gamepad South/East (Xbox A/B).
- `I-08` (P0/D): Deadzone, normalized diagonals, no doubled stick/D-pad input; explicit rejoin to same slot and neutral input before resuming. Never silently reassign devices.

Verification / expected evidence: Tests for press/hold/release and multiple fixed ticks.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Held button does not auto-fire or repeat interact.
- [x] #2 no partner routing.
- [x] #3 both actions independent.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add semantic Cast and Interact edges sampled from each bound keyboard or gamepad using the documented defaults.\n2. Buffer fresh edges until gameplay consumes them once, independent of render-frame/fixed-tick timing; use just-pressed semantics to prevent hold-repeat.\n3. Test press/hold/release, independent action categories and player routing, and one-time consumption across ticks, then run required Nix checks.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Verification: all three acceptance criteria have automated evidence. Tests exercise press, held state, release/repress, simultaneous independent Cast and Interact edges, player-specific routing, buffered availability, and empty subsequent consumption. Required Nix formatting, check, clippy with -D warnings, workspace tests (22 passed), context refresh, and diff check passed. Physical keyboard/gamepad presses were not tested on hardware.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added per-player Cast and Interact semantic edges from bound keyboard and gamepad devices using the documented defaults. Only just-pressed input creates edges; the buffer preserves them until drained once and clears pending edges on leaving Playing. Tests cover hold/release, independent actions, routing, and one-time consumption. README documents defaults. All 22 workspace tests and required Nix checks passed; physical device presses remain unverified.
<!-- SECTION:FINAL_SUMMARY:END -->
