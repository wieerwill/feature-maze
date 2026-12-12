---
id: TASK-59.1
title: M4-04.1 - Implement map-authored goal destinations
status: Done
assignee:
  - '@codex'
created_date: '2026-12-12T19:35:00Z'
updated_date: '2026-12-12T19:46:54Z'
labels:
  - G-07
  - S-07
  - goal-destination
milestone: m-4
dependencies: []
documentation:
  - README.md
  - requirements.md
modified_files:
  - src/goal.rs
  - src/world/level.rs
  - src/world/lifecycle.rs
  - assets/fixtures/level-001.tmx
  - assets/fixtures/level-002.tmx
  - assets/fixtures/level-003.tmx
  - assets/fixtures/README.md
  - README.md
  - requirements.md
parent_task_id: TASK-59
priority: medium
type: feature
ordinal: 91000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Scoped implementation slice of TASK-59. Goal objects will optionally name a relative destination TMX asset, allowing simultaneous arrival at different authored goals to route to different maps. Use the existing numbered fixtures as the progression chain; preserve their layouts and start positions.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Goal accepts an optional nonempty relative .tmx destination resolved beside its source map.
- [x] #2 Both players must overlap the same goal; its own destination selects the next map, and multiple goals may route independently.
- [x] #3 A goal without a destination finishes the run; invalid or missing destinations fail safely.
- [x] #4 The numbered fixtures form level-001 to level-004 progression, with map edits limited to goal destination properties.
- [x] #5 Automated tests cover destination parsing, routing, final completion, and fixture validity.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Extend the Tiled Goal schema and validated level definition with an optional relative destination.
2. Route simultaneous goal completion through the existing loading lifecycle, resolving TMX and Bevy asset paths beside the current map.
3. Support multiple goals and deterministically choose a reached goal by stable object ID. A goal without a destination remains final completion.
4. Add sibling-file destinations to goals in level-001 through level-003; leave level-004 final and preserve all start positions and map layouts.
5. Update the Tiled contract and test parsing, routing, final completion, asset failures, and clean reload.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented optional map-authored Goal destinations and deterministic routing across level-001.tmx through level-004.tmx. Two-player same-goal gating and final goals are covered by unit tests. Invalid or missing destination paths are validated and fail through the existing safe load fallback. Verified: cargo fmt --all; cargo check; cargo clippy --workspace --all-targets --all-features -- -D warnings; cargo test --workspace --locked (140 passed); just context. cargo run started successfully for manual play; this environment run only verified startup, not a human-controlled full level chain.
<!-- SECTION:NOTES:END -->
