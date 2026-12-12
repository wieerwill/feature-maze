---
id: TASK-46
title: M2-17 - Implement clean level reset
status: Done
assignee:
  - '@codex'
created_date: '2026-12-11T22:11:16Z'
updated_date: '2026-12-12T15:29:13Z'
labels:
  - seed-M2-17
  - priority-P0
  - owner-agent
  - S-08
  - U-04
milestone: m-2
dependencies:
  - TASK-45
  - TASK-41
  - TASK-43
documentation:
  - requirements.md
  - README.md
modified_files:
  - README.md
  - src/debug.rs
  - src/main.rs
  - src/state.rs
  - src/input/mapping.rs
  - src/input/pause.rs
  - src/features.rs
  - src/abilities.rs
  - src/slow_motion.rs
  - src/camera.rs
  - src/world/lifecycle.rs
priority: high
type: task
ordinal: 45000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M2-17
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M2-08
Requirement references: S-08, U-04

Implementation steps:
- Reload authored preset and all level-owned state.
- clear projectiles, feedback, pending intents, timers and consumed triggers.
- retain joined devices and gate held controls.

Requirement context:
- `S-08` (P0/D): Debug reset reloads level preset, positions, barriers, triggers, mana and camera while retaining device bindings.
- `U-04` (P0/D): Minimal completion overlay for first level; debug reset available in development.

Verification / expected evidence: Three reset cycles with mutated state and entity counts.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Repeated reset restores initial positions, barriers, mana, mappings, checkpoints and camera.
- [x] #2 no duplicate entities.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Trace persistent and transient gameplay state across level loading, including projectiles, feature mappings, input buffers, checkpoints, slow motion, and camera follow.
2. Add a development-only reset input from active, paused, and complete states that reloads through the existing Loading lifecycle while preserving LobbyAssignments.
3. Clear stale state, force neutral-input gating, despawn prior level-owned entities before spawning the reload, and reset camera and transient effects.
4. Test repeated reset behavior, restored defaults, and no duplicate entities; document the manual reset check and run required Nix checks.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Added development-only R reset from Playing, Paused, and Complete through the existing Loading lifecycle. Reload clears old level-owned entities, restores the authored preset/positions/barriers/traps/checkpoints/mana, resets mappings and movement/action buffers, clears projectiles/feature requests/feedback, restores normal virtual-time speed and camera origin, and preserves LobbyAssignments. Held controls remain blocked until neutral. README documents the reset walkthrough.

Verification: cargo fmt --all, cargo check, cargo clippy --workspace --all-targets --all-features -- -D warnings, cargo test --workspace (130 passed), just context, and git diff --check. Tests cover three mutated level reloads without duplicate entities, fresh positions/mana/barriers/traps, restored input mapping with retained keyboard bindings and neutral gating, projectile/feature/timer/camera cleanup, and reset availability in active, paused, and complete states. Manual gameplay reset check was documented but not run.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Development reset uses R to reload through Loading from play, pause, or completion. It restores authored level state and clears transient gameplay state while retaining joined devices and requiring held controls to be released. Repeated reset tests restore positions, mana, barriers, triggers, and entity counts without duplicates; reset key coverage includes all three supported states. All required Nix checks passed. The manual reset walkthrough is documented in README and remains for human review.
<!-- SECTION:FINAL_SUMMARY:END -->
