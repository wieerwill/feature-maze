---
id: TASK-99
title: Support Tiled-authored music per level with crossfade
status: Done
assignee:
  - '@agent'
created_date: '2026-12-17T11:53:02Z'
updated_date: '2026-12-17T12:36:43Z'
labels: []
dependencies: []
modified_files:
  - src/audio.rs
  - src/world/level.rs
  - src/world/lifecycle.rs
  - src/abilities.rs
  - assets/levels/level-001.tmx
  - assets/levels/level-002.tmx
  - assets/levels/level-003.tmx
  - assets/levels/level-004.tmx
  - assets/fixtures/doors.tmx
  - assets/fixtures/invalid/missing-music.tmx
  - README.md
priority: medium
type: feature
ordinal: 101000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Music is currently one global track started at Startup. Level designers need to pick the music per level in Tiled; a level without an entry must be silent, and changing track between levels should crossfade instead of cutting.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Optional string map property `music` (path relative to assets/) is parsed into LevelDefinition::music_path; missing property means no music
- [x] #2 Malformed (empty, absolute, backslash, `..`, non-.ogg) or non-existent music paths fail level validation with the map path in the message
- [x] #3 Entering Playing keeps the same track when the path is unchanged, crossfades to a different track, and fades out to silence for a level without music
- [x] #4 Crossfade uses an equal-power curve on real time and only advances while Playing
- [x] #5 level-001..004 set the music property to audio/forest_frolic_loop.ogg; fixtures cover set and unset cases
- [x] #6 README documents the property and crossfade; fmt, check, clippy and workspace tests pass
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Parse and validate `music` in src/world/level.rs and expose it via LevelLifecycle.
2. Rework src/audio.rs: select on OnEnter(Playing), MusicFade component, equal-power fade system on Time<Real> while Playing.
3. Add property to level-001..004 and fixtures; add tests.
4. Update README; run fmt/check/clippy/test and just context.

5. Review and refactor task 99. Share the fade clock and relative-path validation, cover revalidation and interrupted fades, then rerun the required checks.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Resuming the existing parser and map edits. Use a one-second equal-power fade and preserve live playback when the target path is unchanged. Verify with a playable music fixture and headless Bevy tests.

Tiled offscreen export confirmed the string music property on levels 001–004 and the doors fixture, and confirmed it is absent from the schema fixture. The shipped OGG decoded successfully with FFmpeg. Rust fmt, check and strict Clippy passed after correcting the test imports. Workspace tests are running.

All music tests passed on the first workspace run. Five existing Level 001 assertions expected the old one-trap, one-stone layout. The committed map already contains four of each, so the existing tests were updated to verify current authored counts and that destroying stone 42 leaves the other stones intact. The first run ended with:

test result: FAILED. 217 passed; 5 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s
error: test failed, to rerun pass `--bin bevy-nix-template`

Clean-code review consolidated per-track clocks into one mixer clock, reused relative-path validation, and made public validation recheck music paths before accessing the filesystem. Added coverage for interrupted fades and for a parent-relative path that resolves to an existing track. The stone test now compares rendered IDs independently of authored order.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Tiled maps choose an optional assets-relative OGG track. The game keeps playback position for an unchanged track, uses a one-second equal-power fade for track changes, and fades to silence when the property is omitted. Fades advance in real time during play only. Maps, fixtures, and authoring instructions are updated. Five stale Level 001 test assertions now match the authored four-stone, four-trap layout. Cargo fmt, check, strict Clippy and all 222 workspace tests passed. Tiled exports and FFmpeg decoding passed, and just context was refreshed. In-game listening on a physical audio device remains unverified.

Refactor verified with cargo fmt --all, cargo check, cargo clippy --workspace --all-targets --all-features -- -D warnings, and all 223 workspace tests. Refreshed just context. Physical audio playback remains unverified.
<!-- SECTION:FINAL_SUMMARY:END -->
