---
id: TASK-110
title: Use original Freesound titles for effects and credits
status: Done
assignee:
  - '@codex'
created_date: '2026-12-20T06:53:29Z'
updated_date: '2026-12-20T06:55:13Z'
labels: []
dependencies:
  - TASK-109
modified_files:
  - src/audio/effects.rs
  - src/ui/start_menu.rs
  - assets/audio/sfx/CREDITS.md
  - assets/audio/sfx/Complete.ogg
  - assets/audio/sfx/Fire - Rpg.ogg
  - assets/audio/sfx/Heavy glass break 1.ogg
  - assets/audio/sfx/Magic Enchantment.ogg
  - assets/audio/sfx/Ping Sound Ricochet.ogg
  - assets/audio/sfx/Power down - Rpg.ogg
  - assets/audio/sfx/Soft Magic Spell Cast Whoosh (Fantasy RPG).ogg
  - assets/audio/sfx/UI Button Click.ogg
ordinal: 112000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Make each local effect traceable to its creator and original title.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 All eight clips retain their bytes and load under the source title with an .ogg extension.
- [x] #2 The credits screen and source table show every full title and creator.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Match the saved source titles, rename files, update paths and credits, run Rust checks and inspect the credits screen.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Verified eight names and creators against the saved Freesound pages and compared all audio bytes to the staged originals. Passed cargo fmt --all, cargo check, cargo clippy --workspace --all-targets --all-features -- -D warnings, cargo test --workspace (240 passed), cargo build and git diff --check. Confirmed all eight titles fit in the 1280x720 native credits screen and captured menu audio in headless Sway. Run cargo run and press C to review.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Renamed the eight Ogg clips to their exact source titles, kept audio bytes intact, updated routing tests and credited each creator by title. The credits fit at 720p.
<!-- SECTION:FINAL_SUMMARY:END -->
