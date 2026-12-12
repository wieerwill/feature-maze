---
id: TASK-30
title: M2-01 - Implement ability slots and preset assignment
status: Done
assignee:
  - '@codex'
created_date: '2026-12-11T22:10:35Z'
updated_date: '2026-12-12T12:41:27Z'
labels:
  - seed-M2-01
  - priority-P0
  - owner-agent
  - A-01
  - F-05
milestone: m-2
dependencies:
  - TASK-29
documentation:
  - requirements.md
  - README.md
modified_files:
  - README.md
  - src/model.rs
  - src/world/level.rs
  - src/world/lifecycle.rs
priority: high
type: task
ordinal: 29000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M2-01
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M2-01
Requirement references: A-01, F-05

Implementation steps:
- Represent typed red/blue spell in one active slot with straightforward extension to four.
- initialize from level preset.
- keep mana and identity separate.

Requirement context:
- `A-01` (P0/C): Witch starts with red fireball, Druid blue, unless level preset overrides. One active ability per character initially; architecture extensible to four.
- `F-05` (P0/C): Effects persist until replaced in same category or level end. Next level starts with explicit preset for controls and abilities.

Verification / expected evidence: Preset and slot unit tests.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Default Witch red/Druid blue.
- [x] #2 alternate preset works.
- [x] #3 no duplicate character state.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Define a typed ability preset containing slots for Witch and Druid, and register the default and alternate loadouts.
2. Resolve each level’s initial_preset_id during loading and attach its character-specific AbilitySlots component to the existing player entity.
3. Add default and alternate preset tests, document the registry, and run the required Nix checks.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented a typed AbilityPreset and a level ability-preset registry with intro_default and alternate_colors. Level validation uses registry IDs, and level spawning attaches the selected AbilitySlots component to the existing immutable Witch/Druid identity entity. README documents both presets and clarifies that movement/action mappings still use standard defaults. Verification: cargo fmt --all, cargo check --locked, cargo clippy --workspace --all-targets --all-features -- -D warnings, cargo test --workspace --locked (63 passed), and just context all passed. Lifecycle tests verify default and alternate assignments, fixed player identities, and empty unused slots.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Implemented level-selected ability slots for the two fixed characters. The intro_default preset gives Witch red and Druid blue; alternate_colors reverses those abilities. Verified both loadouts are attached to the existing player entities without changing player identities. Required Nix formatting, check, Clippy, tests (63 passed), and context refresh succeeded.
<!-- SECTION:FINAL_SUMMARY:END -->
