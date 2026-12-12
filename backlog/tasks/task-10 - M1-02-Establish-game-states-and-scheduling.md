---
id: TASK-10
title: M1-02 - Establish game states and scheduling
status: Done
assignee:
  - '@codex'
created_date: '2026-12-11T22:09:44Z'
updated_date: '2026-12-11T23:52:47Z'
labels:
  - seed-M1-02
  - priority-P0
  - owner-agent
  - E-05
  - E-06
  - I-06
milestone: m-1
dependencies:
  - TASK-9
documentation:
  - requirements.md
  - README.md
modified_files:
  - src/state.rs
  - src/main.rs
priority: high
type: task
ordinal: 9000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M1-02
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M1-01
Requirement references: E-05, E-06, I-06

Implementation steps:
- Implement lobby/loading/playing/paused/complete states and explicit ordered system sets from AGENTS.
- define gameplay versus real-time clock boundary.

Requirement context:
- `E-05` (P0/C): Thin main, focused ECS plugins/systems; components for entity data, resources for shared state, explicit game states and event/message boundaries appropriate to pinned Bevy API. Prefer built-ins.
- `E-06` (P0/D): Separate input, player, abilities, features, world, checkpoint, camera, UI, state and debug. Raw device input becomes semantic intent before gameplay.
- `I-06` (P0/C): Disconnect pauses the entire game and displays a pause overlay.

Verification / expected evidence: Headless state transition and ordering tests.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 No gameplay outside Playing.
- [x] #2 state transitions explicit.
- [x] #3 schedule order documented.
- [x] #4 no giant system.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add explicit game states and allowed transitions in a focused state module.
2. Define ordered gameplay system sets gated to Playing, and document gameplay versus real-time clock use.
3. Integrate the state plugin and verify transitions, gating, and ordering in headless tests.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented GameState, legal transition requests, and ordered gameplay sets gated to Playing. Headless tests verify Lobby, Loading, and Paused gating plus the complete Playing order; workspace checks pass.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added explicit Lobby/Loading/Playing/Paused/Complete states, checked transition requests, and ordered gameplay system sets gated to Playing. Documented virtual gameplay time versus real-time UI feedback. Headless tests verify transition rules, state gating, and schedule order; cargo fmt, cargo check, clippy, and all 7 workspace tests pass.
<!-- SECTION:FINAL_SUMMARY:END -->
