---
id: TASK-44
title: M2-15 - Implement player HUD
status: Done
assignee:
  - '@codex'
created_date: '2026-12-11T22:11:11Z'
updated_date: '2026-12-12T15:10:14Z'
labels:
  - seed-M2-15
  - priority-P0
  - owner-agent
  - U-01
  - U-02
milestone: m-2
dependencies:
  - TASK-37
  - TASK-31
  - TASK-25
documentation:
  - requirements.md
  - README.md
modified_files:
  - src/ui.rs
  - src/main.rs
  - README.md
priority: high
type: task
ordinal: 43000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M2-15
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M2-07
Requirement references: U-01, U-02

Implementation steps:
- Anchor Witch bottom-left and Druid bottom-right.
- show stable label, ability color/text, mana, movement arrows and actual cast/interact bindings.
- read runtime state only.

Requirement context:
- `U-01` (P0/C): Bottom-left and bottom-right player HUDs show current abilities with colors, and full control mappings with arrows/colors. Support up to four ability indicators later.
- `U-02` (P0/D): Show stable character label, mana, action bindings; use labels as well as color for readability.

Verification / expected evidence: Compare HUD to actual actions in all input modes.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 HUD matches current mappings immediately after exchange.
- [x] #2 readable without color alone.
- [x] #3 no clipping on resize.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Inspect Bevy 0.20.1 UI text and responsive layout APIs plus existing player, ability, input-binding, and mapping components.
2. Add bottom-left Witch and bottom-right Druid panels that read current runtime values and label ability colors, mana, movement directions, and semantic Cast/Interact keys.
3. Format control lines from the active device and action mapping; update on state changes and keep panels inside the fixed 16:9 viewport during resize.
4. Test text formatting for each mapping family and verify panel layout constraints; document manual checks for all input modes and run required Nix checks.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Added two bottom-corner HUD panels hidden outside play/pause. They read PlayerIdentity, AbilitySlots, AbilityResources, LobbyAssignments, and InputMappings; display named and color-coded ability labels, rounded mana, all four physical-to-mapped movement directions, and semantic Cast/Interact buttons. HUD runs in CameraAndHud so successful feature mapping changes appear on the next update. Panels use 42% viewport widths capped at 432px with 2% margins. Tests cover live remapping, keyboard/gamepad labels, ability colors, and fit at 640, 1024, and 1920 logical widths. README documents all input modes and aspect-ratio checks. Verification: cargo fmt --all, cargo check, cargo clippy --workspace --all-targets --all-features -- -D warnings, cargo test --workspace (121 passed), just context, and git diff --check. Manual visual resize and physical-input review is documented for the M2 gate but was not run here.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The HUD displays current ability colors and names, mana, movement outputs, and actual semantic action buttons for both players. Mapping changes refresh on the next gameplay update; panels are percentage-sized and anchored inside the viewport. All 121 workspace tests pass, including live text refresh and mapping coverage. README contains the manual all-input-mode and resize walkthrough for M2 review.
<!-- SECTION:FINAL_SUMMARY:END -->
