---
id: TASK-36
title: M2-07 - Define typed feature registry
status: Done
assignee:
  - '@codex'
created_date: '2026-12-11T22:10:50Z'
updated_date: '2026-12-12T13:48:20Z'
labels:
  - seed-M2-07
  - priority-P0
  - owner-agent
  - F-01
  - F-02
  - F-03
  - F-05
  - F-10
milestone: m-2
dependencies:
  - TASK-30
  - TASK-18
  - TASK-12
documentation:
  - requirements.md
  - README.md
modified_files:
  - src/features.rs
  - src/main.rs
  - src/world/level.rs
  - src/world/lifecycle.rs
  - README.md
priority: high
type: task
ordinal: 35000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M2-07
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M2-03
Requirement references: F-01, F-02, F-03, F-05, F-10

Implementation steps:
- Define per-player absolute movement/action replacements and shared ability exchange.
- validate authored feature IDs and presets.
- omitted category preserves current state.

Requirement context:
- `F-01` (P0/C): Features are predefined by level design, not random. Reproducibility enables puzzle design and testing.
- `F-02` (P0/C): Every feature affects both players; mappings may differ per player. Ability exchange changes character-owned abilities, not identities or controller routing.
- `F-03` (P0/C): Multiple independent categories can coexist: movement mapping, action-button mapping, ability assignment.
- `F-05` (P0/C): Effects persist until replaced in same category or level end. Next level starts with explicit preset for controls and abilities.
- `F-10` (P0/D): Initial transformations: identity, invert X/Y, rotations 90/180/270; cast/interact exchange; current ability-slot exchange.

Verification / expected evidence: Registry validation and serialization tests if applicable.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 No randomness.
- [x] #2 invalid IDs rejected.
- [x] #3 combined categories representable.
- [x] #4 both player states included.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Define typed per-player movement/action replacements, an optional shared ability exchange, and a fixed two-player feature definition. Use None for categories that preserve the current state.
2. Add a deterministic typed registry for feature and starting ability-preset IDs, with the existing default entries; use it for authored map reference validation and player ability preset lookup.
3. Test stable predefined entries, invalid feature/preset references, combined categories, omitted categories, and both player effects; document the registry.
4. Run formatting, check, clippy, workspace tests, refresh context, then record evidence and finalize.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Added a typed FeatureRegistry with ordered FeatureId/PresetId keys, explicit per-player optional movement/action replacements, and an optional shared SwapCurrentSlots effect. Default entries define invert_controls as an absolute 180-degree mapping for both players and swap_abilities as a slot exchange; ability presets moved into the same registry. Level loading validates Tiled feature and preset IDs against registry keys and spawns from the typed preset. Tests prove deterministic defaults, invalid feature/preset rejection, combined categories, omitted categories, and both player effects. cargo fmt --all, cargo check, cargo clippy --workspace --all-targets --all-features -- -D warnings, cargo test --workspace (86 passed), just context, and git diff --check passed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Defined the deterministic typed feature registry and wired map feature/preset validation and starting ability assignment through it. Feature data supports per-player absolute movement/action replacements, optional category preservation, shared ability exchange, and both player states. All 86 workspace tests and required Nix checks passed.
<!-- SECTION:FINAL_SUMMARY:END -->
