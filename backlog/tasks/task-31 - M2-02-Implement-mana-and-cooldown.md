---
id: TASK-31
title: M2-02 - Implement mana and cooldown
status: Done
assignee:
  - '@codex'
created_date: '2026-12-11T22:10:38Z'
updated_date: '2026-12-12T12:53:19Z'
labels:
  - seed-M2-02
  - priority-P0
  - owner-agent
  - A-04
  - A-05
  - A-08
milestone: m-2
dependencies:
  - TASK-30
documentation:
  - requirements.md
  - README.md
modified_files:
  - README.md
  - src/abilities.rs
  - src/main.rs
  - src/world/lifecycle.rs
priority: high
type: task
ordinal: 30000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M2-02
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M2-01
Requirement references: A-04, A-05, A-08

Implementation steps:
- Track independent pools, full start, 10-point cost, 3 points per gameplay second, 100 cap, 0.5s cooldown.
- validate before spending.
- no cost for interact.

Requirement context:
- `A-04` (P0/C): Separate mana pools, maximum 100%; each successful shot costs 10 percentage points, regeneration 3 points per second; cannot cast below 10.
- `A-05` (P0/C): Cast cooldown 0.5 seconds, adjustable later.
- `A-08` (P0/D): Mana starts full, regeneration and cooldown use gameplay time; pause freezes them, slow motion scales them. Swap does not reset or exchange mana/cooldown. No auto-fire; interaction costs no mana.

Verification / expected evidence: Boundary and delta tests, independent pools.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Reject below 10 or during cooldown without spending.
- [x] #2 exact threshold works.
- [x] #3 pause freezes.
- [x] #4 swap cannot reset pools.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add one per-player ability resource component with mana initialized to the configured maximum and a ready cast cooldown.
2. Add atomic cast validation/spending plus mana and cooldown advancement using Time<Virtual> in the gameplay ability phase.
3. Attach resource state to each spawned player and test cost/cooldown boundaries, independent pools, pause behavior, and preservation across ability-slot swaps.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented per-player AbilityResources with mana initialized from GameTuning, atomic cast validation/spending, configured cooldown, capped regeneration, and advancement from Time<Virtual>. Timers run after FeatureApplication and before AbilityResolution only in Playing. Level spawn adds the resource component to each existing player entity, independent from AbilitySlots. Tests cover below-threshold and cooldown rejection without mutation, exact-threshold spending, independent pools and cap, paused-state freezing, and slot exchange without resource changes. The cast and HUD tasks are not yet implemented, so resource values are currently test-verified and not visible in-game. Verification: cargo fmt --all, cargo check --locked, cargo clippy --workspace --all-targets --all-features -- -D warnings, cargo test --workspace --locked (68 passed), and just context all passed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added separate per-player mana and cooldown state, initialized from the configured maximum and advanced on virtual gameplay time. Casts reject insufficient mana or active cooldown without spending; exact-threshold casts cost 10 and start the configured 0.5-second cooldown. Pools regenerate at 3 points per gameplay second, cap at 100, freeze while paused, and remain with their player when ability slots are exchanged. All four acceptance criteria are covered; 68 workspace tests and the required Nix checks passed. Current values await the planned cast and HUD integration to become visible in-game.
<!-- SECTION:FINAL_SUMMARY:END -->
