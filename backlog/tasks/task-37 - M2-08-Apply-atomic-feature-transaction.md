---
id: TASK-37
title: M2-08 - Apply atomic feature transaction
status: Done
assignee:
  - '@codex'
created_date: '2026-12-11T22:10:53Z'
updated_date: '2026-12-12T14:00:54Z'
labels:
  - seed-M2-08
  - priority-P0
  - owner-agent
  - F-02
  - F-03
  - F-04
  - F-05
  - F-11
  - I-09
  - I-10
  - A-08
milestone: m-2
dependencies:
  - TASK-36
  - TASK-31
  - TASK-19
documentation:
  - requirements.md
  - README.md
modified_files:
  - src/features.rs
  - src/input/actions.rs
  - src/input/mapping.rs
  - src/input/mod.rs
  - src/main.rs
priority: high
type: task
ordinal: 36000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M2-08
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M2-03
Requirement references: F-02, F-03, F-04, F-05, F-11, I-09, I-10, A-08

Implementation steps:
- Compute both new states before committing.
- swap current slots once.
- preserve mana/cooldown, identity, traversal and bindings.
- invalidate pending intents.
- emit feedback notification after commit.

Requirement context:
- `F-02` (P0/C): Every feature affects both players; mappings may differ per player. Ability exchange changes character-owned abilities, not identities or controller routing.
- `F-03` (P0/C): Multiple independent categories can coexist: movement mapping, action-button mapping, ability assignment.
- `F-04` (P0/C): Movement mappings are absolute relative to standard controls, not accumulated. Standard controls can be restored.
- `F-05` (P0/C): Effects persist until replaced in same category or level end. Next level starts with explicit preset for controls and abilities.
- `F-11` (P0/D): Atomic both-player transaction; stable trigger-ID order for simultaneous distinct features; deduplicate same trigger.
- `I-09` (P0/C): Movement and actions held during a feature change must be released before reinterpretation; analog controls must return to neutral.
- `I-10` (P0/D): Conservatively gate all gameplay controls on both devices at exchange; clear stale intents and require fresh action edges.
- `A-08` (P0/D): Mana starts full, regeneration and cooldown use gameplay time; pause freezes them, slow motion scales them. Swap does not reset or exchange mana/cooldown. No auto-fire; interaction costs no mana.

Verification / expected evidence: Transaction regression tests including held input and depleted mana.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Double swap restores slots.
- [x] #2 repeated absolute rotation unchanged.
- [x] #3 independent categories persist.
- [x] #4 no half-applied state or stale cast.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Compute both players' replacement mappings and ability slots from current state before mutation.
2. Commit all categories together while preserving identity, mana/cooldown, traversal, and controller bindings.
3. Clear stale movement/action intents, block controls until both bindings are neutral, and publish a post-commit feature notification.
4. Add transaction regressions for double swap, absolute replacement, independent categories, held input, resource preservation, and missing-player atomicity; run the required Nix checks.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Prepared both players state before mutation and committed mappings plus ability slots together. The transaction preserves identity, facing, and separate mana/cooldown components; it clears mapped movement and queued action edges, blocks the shared input gate until neutral, and publishes FeatureApplied after commit. Regression coverage: double swap, repeated absolute rotation, independent categories, zero mana/cooldown preservation, stale intent clearing, notification, and missing-player atomicity. Verification: cargo fmt --all, cargo check, cargo clippy --workspace --all-targets --all-features -- -D warnings, cargo test --workspace (91 passed), just context, and git diff --check.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Implemented atomic feature application for both players. Mapping replacements are absolute, slot exchange preserves each player identity and resources, stale intents are cleared, all controls are gated until neutral, and successful commits publish trigger/feature notification. Verified with required formatting, check, strict Clippy, 91 workspace tests, context refresh, and diff check.
<!-- SECTION:FINAL_SUMMARY:END -->
