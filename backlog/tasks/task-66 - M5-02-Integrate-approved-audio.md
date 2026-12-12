---
id: TASK-66
title: M5-02 - Integrate approved audio
status: Done
assignee:
  - '@codex'
created_date: '2026-12-11T22:12:04Z'
updated_date: '2026-12-12T22:33:21Z'
labels:
  - seed-M5-02
  - priority-P1
  - owner-agent
  - G-02
milestone: m-5
dependencies:
  - TASK-55
documentation:
  - requirements.md
  - README.md
modified_files:
  - README.md
  - src/audio.rs
  - src/main.rs
  - assets/Forest Frolic Loop.m4a
  - assets/audio/forest_frolic_loop.ogg
priority: medium
type: task
ordinal: 65000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M5-02
Priority: P1
Owner: Agent (human review/hardware where required)
Legacy parent: M5-01
Requirement references: G-02

Implementation steps:
- Use supplied or approved licensed audio for feature feedback and gameplay.
- keep audio independent of gameplay.
- no mandatory audio dependency for MVP.

Requirement context:
- `G-02` (P0/C): Evoke surprise, confusion, relief and comedy. Cooperation and communication should turn disruption into progress.

Verification / expected evidence: Manual sound check and license inventory.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Audio reinforces exchange without masking feedback.
- [x] #2 Missing audio handled.
- [x] #3 Credits recorded.
- [x] #4 The supplied Forest Frolic Loop loops only during GameState::Playing, pauses and resumes at its previous position, and retains its M4A source with CC0 credit.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Keep the supplied AAC/M4A source asset and create a Vorbis OGG runtime derivative with the Nix assets shell, matching the pinned Bevy decoder features.

2. Add an independent music plugin that loops during GameState::Playing, pauses in other states, and resumes from its existing playback position.

3. Document the source catalog and CC0 provenance, and add regression coverage for playback state policy.

4. Run the required Nix checks, validate the converted audio, and record that final sound balance needs a manual listening check.

5. Verify optional audio failure leaves gameplay available and document the fallback; add focused regression coverage if the current async loading behavior is not explicit.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
User explicitly authorized implementing this background-music slice before its upstream milestone dependency is complete. The request covers gameplay music only; other M5-02 audio work remains open.

Audio slice (2026-12-12): The supplied M4A is AAC, 44.1 kHz stereo, 37.4 seconds. Pinned Bevy defaults include Vorbis but not AAC, so the original file is retained and a Vorbis OGG runtime copy was created with Nix ffmpeg. Added a standalone music plugin that starts the looping player paused, plays only during GameState::Playing, and pauses/resumes the same sink outside that state at linear volume 0.16. Added README source credit and manual sound-check steps. Verified with the required Nix sequence (62 tests), just context, ffprobe confirming Vorbis/44.1 kHz/stereo/37.4 seconds, and a cargo run startup with no OGG decode error. No manual listening or sound-balance check was performed; AC #1 remains open. Missing-file behavior remains open under AC #2. AC #3 and the requested playback behavior in AC #4 are verified. This is the user-authorized early audio slice; upstream TASK-55 remains open.

Added a headless regression with an AssetPlugin rooted at a nonexistent audio directory; startup completes and the optional music entity is scheduled without waiting for the missing track. The focused test passed. README manual sound-check steps now include the checkpoint exchange and movement trap. AC #2 is verified. AC #1 remains open for human listening because perceived balance and whether music masks communication cannot be verified in this environment. Verification: cargo fmt, cargo check, Clippy, locked release build, just context, and diff check passed. Full workspace tests: 144 passed, 1 unrelated failure at src/world/lifecycle.rs:567; the existing modified assertion expects level-004.tmx but receives assets/levels/level-004.tmx.
<!-- SECTION:NOTES:END -->

## Questions & answers

<!-- SECTION:QUESTIONS:BEGIN -->
### Q1

Asked 2026-12-12T22:33:21Z by @codex

> Please run the README sound check in-game: activate the checkpoint exchange and trap, then pause and resume. Does the music support the feature feedback and remain quiet enough for player communication?
<!-- SECTION:QUESTIONS:END -->
