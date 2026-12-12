---
id: TASK-28
title: M1-20 - Pause on device loss and rejoin
status: Done
assignee:
  - '@codex'
created_date: '2026-12-11T22:10:29Z'
updated_date: '2026-12-12T10:06:37Z'
labels:
  - seed-M1-20
  - priority-P0
  - owner-agent
  - I-06
  - I-08
  - U-03
  - U-09
milestone: m-1
dependencies:
  - TASK-15
  - TASK-19
  - TASK-10
documentation:
  - requirements.md
  - README.md
modified_files:
  - src/input/lobby.rs
  - src/input/pause.rs
  - src/input/mod.rs
  - src/input/movement.rs
  - src/input/mapping.rs
  - README.md
priority: high
type: task
ordinal: 27000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M1-20
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M1-08
Requirement references: I-06, I-08, U-03, U-09

Implementation steps:
- Detect disconnect, freeze gameplay and clear intents.
- show overlay.
- explicit rejoin same slot and neutral controls before resume.
- Escape pause default.

Requirement context:
- `I-06` (P0/C): Disconnect pauses the entire game and displays a pause overlay.
- `I-08` (P0/D): Deadzone, normalized diagonals, no doubled stick/D-pad input; explicit rejoin to same slot and neutral input before resuming. Never silently reassign devices.
- `U-03` (P0/C): Pause overlay on controller loss.
- `U-09` (P0/D): Escape during gameplay opens pause; Space starts when both slots ready.

Verification / expected evidence: Simulated lifecycle and physical reconnect when available.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Unplug while moving/casting pauses.
- [x] #2 no silent reassignment.
- [x] #3 resume without stale input.
- [x] #4 timers frozen.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add explicit gamepad unbind and same-slot rejoin operations to LobbyAssignments without changing device-to-player identity.
2. Handle disconnect and Escape by clearing pending intents/actions, pausing gameplay time, and showing a pause overlay; require an explicit South-button rejoin, neutral controls, then Space/Escape to resume.
3. Test disconnect state, stable slot assignment, neutral resume gating, and paused virtual time; run the full required Nix verification sequence. Record physical reconnect testing as a hardware limitation if unavailable.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented GamepadConnectionEvent handling, explicit same-slot South-button rejoin, neutral-control resume confirmation, Escape/Space pause flow, pause overlay, stale movement/action clearing, and Time<Virtual> pause/resume. Simulated disconnect while movement and cast intents were pending; verified transition to Paused, cleared inputs, blocked gate, stable slot rejoin, neutral resume conditions, and paused virtual time. Physical unplug/reconnect has not been exercised on a controller in this environment. Full Nix verification passed: cargo fmt --all; cargo check --locked; cargo clippy --workspace --all-targets --all-features -- -D warnings; cargo test --workspace --locked (51 passed); just context; git diff --check.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added gameplay pause on bound gamepad disconnect or Escape, clears stale input/actions, freezes virtual time, and displays a pause overlay. Rejoining requires a South press and restores the vacant player slot only; all bound controls must be neutral and the player must press Space to resume. Simulated disconnect, slot, neutral gate, and time tests pass. Full required Nix checks pass with 51 tests. Physical unplug/reconnect remains unverified pending available hardware.
<!-- SECTION:FINAL_SUMMARY:END -->
