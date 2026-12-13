---
id: TASK-91
title: Add per-level countdown timer configured in Tiled
status: In Progress
assignee: []
created_date: '2026-12-13T12:40:31Z'
updated_date: '2026-12-13T12:41:32Z'
labels: []
milestone: m-4
dependencies: []
modified_files:
  - src/level_timer.rs
  - src/ui.rs
  - src/world/level.rs
  - src/world/lifecycle.rs
  - src/main.rs
  - README.md
  - requirements.md
priority: medium
type: feature
ordinal: 94000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Levels had no time pressure. A countdown makes the co-op run tense and forces a retry when players stall. Authors set the limit per map in Tiled via the optional int map property time_limit_seconds; omitting it leaves the level untimed. Expiry reuses the existing Playing to Loading reload path (same as the debug R reset). The timer uses real time so slow motion does not stretch it, and it freezes while paused.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Map property time_limit_seconds (positive int) is parsed into LevelDefinition; zero, negative or non-integer values fail level validation with the map path
- [ ] #2 HUD shows the remaining time as TIME m:ss at the top right during Playing and Paused, turns red at 10 seconds or less, and is hidden for untimed levels
- [ ] #3 When the timer reaches zero the level reloads from its authored start and the timer restarts
- [ ] #4 Reaching the goal on the same frame the timer expires wins over the reset
- [x] #5 Production levels 1 to 4 declare time_limit_seconds and README and requirements document the property
- [ ] #6 Manual playtest confirms the countdown display, pause freeze and reset at 0:00 in the running game
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Add LevelTimer resource and plugin ticking real time in GameplaySet::AbilityResolution; start it from finish_level_load; add top-right HUD panel in ui.rs; parse the property in world/level.rs; add fixtures, tests and docs.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented 2026-12-13: src/level_timer.rs (new), src/ui.rs, src/world/level.rs, src/world/lifecycle.rs, src/main.rs, level-001..004.tmx (placeholder limits 240/300/300/360 s, to be tuned by the human author), fixtures level-schema.tmx and invalid/invalid-time-limit.tmx. Verified: cargo fmt, cargo check, clippy -D warnings, cargo test --workspace (187 passed), just context. Not yet verified: visual HUD and in-game reset, which need a manual playtest.

HUD moved from top left to top right on request (2026-12-13).
<!-- SECTION:NOTES:END -->
