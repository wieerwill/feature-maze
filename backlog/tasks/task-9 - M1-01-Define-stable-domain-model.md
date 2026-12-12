---
id: TASK-9
title: M1-01 - Define stable domain model
status: Done
assignee:
  - '@codex'
created_date: '2026-12-11T22:09:42Z'
updated_date: '2026-12-11T23:39:04Z'
labels:
  - seed-M1-01
  - priority-P0
  - owner-agent
  - I-01
  - W-02
  - A-01
  - E-05
  - E-06
milestone: m-1
dependencies:
  - TASK-8
documentation:
  - requirements.md
  - README.md
modified_files:
  - src/main.rs
  - src/model.rs
priority: high
type: task
ordinal: 8000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M1-01
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M1-01
Requirement references: I-01, W-02, A-01, E-05, E-06

Implementation steps:
- Define PlayerId, CharacterKind, LevelId, stable object IDs, typed mappings, ability slots and centralized tuning.
- separate immutable identity from mutable gameplay.

Requirement context:
- `I-01` (P0/C): Exactly two local players: Witch and Druid. Character identity remains stable in the world. Controller-to-character binding never swaps.
- `W-02` (P0/C): Witch can traverse chasm areas that Druid cannot; Druid can traverse tunnel areas that Witch cannot. These are intrinsic identity permissions, not swapped spell slots.
- `A-01` (P0/C): Witch starts with red fireball, Druid blue, unless level preset overrides. One active ability per character initially; architecture extensible to four.
- `E-05` (P0/C): Thin main, focused ECS plugins/systems; components for entity data, resources for shared state, explicit game states and event/message boundaries appropriate to pinned Bevy API. Prefer built-ins.
- `E-06` (P0/D): Separate input, player, abilities, features, world, checkpoint, camera, UI, state and debug. Raw device input becomes semantic intent before gameplay.

Verification / expected evidence: Unit tests for identity and typed defaults.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Two distinct stable identities.
- [x] #2 ability slot changes cannot change traversal or binding.
- [x] #3 defaults centralized.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add compact typed domain definitions for the two stable player identities, intrinsic traversal kind, scoped level/object IDs, four-slot ability assignments, and centralized tuning defaults. Keep identity data separate and ECS-immutable from mutable ability slots. 2. Add focused unit tests for the two identity mappings, traversal invariance after ability-slot changes, scoped IDs, and centralized defaults. 3. Run formatting, check, clippy, tests, release build, and refresh context; record each acceptance result.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Results:
- Added PlayerId and an immutable PlayerIdentity component that fixes Player One to Witch and Player Two to Druid. CharacterKind traversal permissions are intrinsic and independent of ability slots.
- Added typed AbilityKind and AbilitySlot values, fixed four-slot storage, and per-character starting abilities. StableObjectId scopes Tiled object IDs by LevelId.
- Added GameTuning as a centralized Bevy Resource and initialized it in main. Defaults match the existing provisional values and required mana/cooldown values.
- Unit tests cover distinct identities, both characters traversal and binding invariance after ability mutations, level-scoped stable IDs, starting abilities, four-slot capacity, and tuning defaults.
- cargo fmt --all, cargo check --locked, cargo clippy --workspace --all-targets --all-features -- -D warnings, cargo test --workspace --locked (5 passed), cargo build --release --no-default-features --locked, and just context all succeeded.
- git diff --check passed. No manual gameplay interaction applies to this domain-model task; no production levels were touched.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added stable typed player identities, intrinsic traversal rules, level-scoped object IDs, four typed ability slots, and centralized tuning defaults. Tests prove both identities and traversal/binding invariance across ability changes. Formatting, check, clippy, all 5 workspace tests, locked release build, and context refresh passed.
<!-- SECTION:FINAL_SUMMARY:END -->
