---
id: TASK-94
title: Add directional top-down Witch and Druid sprites
status: Done
assignee: []
created_date: '2026-12-13T13:12:10Z'
updated_date: '2026-12-13T13:45:23Z'
labels:
  - visuals
  - player
  - pixel-art
dependencies: []
modified_files:
  - README.md
  - src/player/mod.rs
  - src/world/lifecycle.rs
  - assets/spritesheet.png
  - assets/player-characters.png
priority: high
type: feature
ordinal: 97000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The game currently renders Witch and Druid as flat colored rectangles, so players cannot recognize their characters or facing while moving. Add readable pixel-art characters that match the existing 32-unit player collision footprint and ground palette.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The supplied assets/spritesheet.png remains intact and is normalized as a transparent 128x64 runtime PNG atlas with four 32x32 frames per row: Witch first row, Druid second row.
- [x] #2 Frame 1 in each row is the idle pose; frames 2-4 are a minimal walk cycle in the same source direction.
- [x] #3 Both characters rotate from their top-down source direction to match movement facing; movement frames animate only while the player actually moves, and stopping restores the row idle frame while retaining rotation.
- [x] #4 Each rendered frame is 32x32 and matches the existing 32x32 PlayerBody collision footprint.
- [x] #5 The default gameplay map loads the combined atlas; tests cover character row selection, facing rotation, idle/walk frame behavior, and body alignment.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Preserve the supplied assets/spritesheet.png and create a nearest-neighbor 128x64 runtime copy with four 32x32 frames per row. 2. Map row zero to Witch and row one to Druid, with frame zero idle and frames one through three forming the walk cycle. 3. Keep PlayerBody at 32x32; spawn both rows from the shared image atlas. 4. After movement, rotate the sprite from its source up-facing direction to PlayerFacing, cycle walk frames only when the movement segment advances, and return to idle frame on stop without resetting rotation. 5. Add direction, idle/walk, and body-size tests plus a short README note; run formatting, check, Clippy, workspace tests, and visual inspection.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Verification: cargo fmt --all, cargo check, cargo clippy --workspace --all-targets --all-features -- -D warnings, and cargo test --workspace passed (207 tests). Confirmed the source sheet is 1774x887 RGBA, runtime atlas is 128x64 RGBA, and visually inspected both. GUI play session was not launched.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Integrated the supplied combined Witch and Druid sheet as a 128x64 nearest-neighbor atlas, with 32x32 rows and cells. Witch uses row one and Druid row two; idle frames remain selected while stopped, movement cycles the three walk frames, and sprites rotate with facing. Removed the alternate Witch-only spritesheet. Added tests for atlas selection, animation, facing, and collision alignment, plus README usage notes. Formatting, check, strict Clippy, and all 207 workspace tests passed. Source and runtime sheets were visually inspected; a GUI play session was not launched.
<!-- SECTION:FINAL_SUMMARY:END -->
