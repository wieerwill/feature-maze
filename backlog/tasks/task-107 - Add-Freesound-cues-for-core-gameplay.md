---
id: TASK-107
title: Add Freesound cues for core gameplay
status: Done
assignee:
  - '@codex'
created_date: '2026-12-19T22:18:03Z'
updated_date: '2026-12-19T22:43:35Z'
labels: []
dependencies: []
modified_files:
  - README.md
  - src/abilities.rs
  - src/audio.rs
  - src/audio/effects.rs
  - src/goal.rs
  - src/main.rs
  - src/ui/start_menu.rs
  - assets/audio/sfx/CREDITS.md
  - assets/audio/sfx/barrier_break.ogg
  - assets/audio/sfx/blue_fireball.ogg
  - assets/audio/sfx/checkpoint.ogg
  - assets/audio/sfx/complete.ogg
  - assets/audio/sfx/red_fireball.ogg
  - assets/audio/sfx/reflection.ogg
  - assets/audio/sfx/trap.ogg
type: feature
ordinal: 109000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Give both players audible feedback for ability changes, barrier outcomes, features and joint goals alongside the existing music.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Seven local credited CC0 or CC BY clips play for confirmed outcomes only.
- [x] #2 Pausing stops ordinary effects, goal jingles survive level changes, and missing audio does not block play.
- [x] #3 Regression tests and manual listening instructions cover the cues and music balance.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Use verified Freesound previews, convert to short mono Vorbis clips, connect Bevy messages to a separate effects plugin, document credits and verify via tests and playback checks.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Verified all seven CC0 1.0 Freesound pages and converted high-quality MP3 previews to mono 44.1 kHz Vorbis. Passed cargo fmt --all, cargo check, cargo clippy --workspace --all-targets --all-features -- -D warnings, cargo test --workspace (235 passed), cargo build, git diff --check and just context in the project workflow. Headless Sway and ALSA capture on a disposable silent map matched all seven waveforms, including casts on both sides of the swap and the final jingle. Checked 720p credits. On Level 1, simultaneous casting with music, pause, resume and restart were exercised. PCM was silent during pause and resumed after. No physical listening or subjective mix review.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added seven credited Freesound effects for confirmed actions and joint goals. Bevy handles playback independently of music, with state-scoped cleanup and no backlog when output is unavailable. Regression tests and virtual playback passed. README contains the listening checklist.
<!-- SECTION:FINAL_SUMMARY:END -->
