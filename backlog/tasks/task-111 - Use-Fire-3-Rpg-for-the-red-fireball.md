---
id: TASK-111
title: Use Fire 3 - Rpg for the red fireball
status: Done
assignee:
  - '@codex'
created_date: '2026-12-20T07:37:18Z'
updated_date: '2026-12-20T07:40:18Z'
labels: []
dependencies: []
references:
  - https://freesound.org/people/colorsCrimsonTears/sounds/563536/
modified_files:
  - assets/audio/sfx/Fire 3 - Rpg.ogg
  - assets/audio/sfx/Fire - Rpg.ogg
  - assets/audio/sfx/CREDITS.md
  - src/audio/effects.rs
  - src/ui/start_menu.rs
ordinal: 113000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The requested third fire spell has a stronger, longer sound. Keep the existing mix and other cues intact.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A red cast plays the new local Vorbis cue once and other cues stay unchanged.
- [x] #2 Menu and asset credits identify the new source and the old clip is removed.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Encode Freesound 563536 at the existing format and comparable loudness. Replace the preload, expected path and credits. Verify decoding, routing, rendered credits and captured game audio.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Verified mono Vorbis at 44.1 kHz, 1.95 seconds and -16.7 LUFS. Formatting, check, strict Clippy, 240 workspace tests, context refresh and build passed. On a virtual 1280x720 display, checked Credits and captured F then K in shared keyboard mode with music disabled in a temporary fixture. Each recorded cast matched its intended file with correlation above 0.999. Physical speakers untested.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Replaced the red fireball with Freesound 563536 and updated both credits and the routing test. Captured game audio confirms one Fire 3 cast and unchanged blue playback.
<!-- SECTION:FINAL_SUMMARY:END -->
