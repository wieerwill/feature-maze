---
id: TASK-42
title: M2-13 - Implement slow-motion clock
status: Done
assignee:
  - '@codex'
created_date: '2026-12-11T22:11:05Z'
updated_date: '2026-12-12T14:46:34Z'
labels:
  - seed-M2-13
  - priority-P0
  - owner-agent
  - F-09
  - F-12
  - A-08
milestone: m-2
dependencies:
  - TASK-37
  - TASK-28
documentation:
  - requirements.md
  - README.md
modified_files:
  - src/slow_motion.rs
  - src/main.rs
  - README.md
priority: high
type: task
ordinal: 41000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M2-13
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M2-06
Requirement references: F-09, F-12, A-08

Implementation steps:
- Use provisional 0.35 scale for 0.6 real seconds.
- scale gameplay movement, projectiles, mana and cooldown.
- pause overrides.
- document overlap policy.

Requirement context:
- `F-09` (P0/C): Slow-motion movement during exchange, not a full stop.
- `F-12` (P0/D): Initial slow-motion duration 0.6 real seconds, scale 0.35; pause takes precedence.
- `A-08` (P0/D): Mana starts full, regeneration and cooldown use gameplay time; pause freezes them, slow motion scales them. Swap does not reset or exchange mana/cooldown. No auto-fire; interaction costs no mana.

Verification / expected evidence: Clock tests with pause, overlap and variable delta.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Movement continues slower.
- [x] #2 normal speed restored.
- [x] #3 pause never advances gameplay.
- [x] #4 repeated effects cannot stick.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Inspect Bevy virtual-time controls and existing pause/feature schedules.
2. Add a real-time slow-motion timer triggered by successful FeatureApplied notifications; refresh rather than compound overlapping effects.
3. Set virtual-time speed to the configured scale during the active window and restore normal speed after expiry, preserving pause behavior.
4. Add tests for variable deltas, expiry, overlap, and pause precedence; document the overlap policy and run required Nix checks.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Added SlowMotionPlugin, triggered only by successful FeatureApplied messages, to set Time<Virtual> to the configured scale for the configured real-time window. The real-time clock runs while paused; pause remains authoritative because slow motion never unpauses virtual time. A new successful feature refreshes the 0.6-second window and never compounds scale. Existing movement, projectile, mana, and cooldown updates already consume virtual time. Added tests for variable delta, expiry, overlap, and pause precedence; documented the overlap and pause policy with a manual fixture check. Verification: cargo fmt --all, cargo check, cargo clippy --workspace --all-targets --all-features -- -D warnings, cargo test --workspace (112 passed), just context, and git diff --check.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Successful feature transactions now slow the shared virtual clock to 0.35x for 0.6 real seconds. Overlap refreshes the duration without compounding; pause stays stopped and the real-time window expires during pause. All 112 workspace tests pass, including clock expiry, variable-delta, overlap, and pause tests. README.md documents a manual fixture check.
<!-- SECTION:FINAL_SUMMARY:END -->
