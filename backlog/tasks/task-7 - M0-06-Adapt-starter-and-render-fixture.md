---
id: TASK-7
title: M0-06 - Adapt starter and render fixture
status: Done
assignee:
  - '@codex'
created_date: '2026-12-11T22:09:37Z'
updated_date: '2026-12-11T23:07:54Z'
labels:
  - seed-M0-06
  - priority-P0
  - owner-agent
  - E-03
  - E-05
  - L-10
milestone: m-0
dependencies:
  - TASK-6
documentation:
  - requirements.md
  - README.md
modified_files:
  - src/main.rs
  - src/world.rs
  - README.md
  - assets/fixtures/README.md
  - assets/fixtures/starter.tmx
  - assets/fixtures/starter.tsx
  - assets/fixtures/starter.png
priority: high
type: task
ordinal: 6000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M0-06
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M0-03
Requirement references: E-03, E-05, L-10

Implementation steps:
- Integrate map loading from pinned demo.
- remove mouse navigation, picking, single-player camera and unused dependencies.
- create disposable TMX/TSX fixture with local assets.

Requirement context:
- `E-03` (P0/C): Use upstream `bevy_ecs_tiled/examples/demo_topdown` as starter. Adapt loading and properties; replace single-player mouse navigation and camera.
- `E-05` (P0/C): Thin main, focused ECS plugins/systems; components for entity data, resources for shared state, explicit game states and event/message boundaries appropriate to pinned Bevy API. Prefer built-ins.
- `L-10` (P0/D): Agent may create tiny disposable integration fixture and schema documentation; never overwrite human production maps.

Verification / expected evidence: Screenshot/manual startup and asset inventory.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Native app renders fixture via actual loader.
- [x] #2 thin main.
- [x] #3 no production map touched.
- [x] #4 attribution retained.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Adapt the bootstrap to a thin main and a focused world plugin that uses the pinned Tiled plugin to load a local disposable map. Keep mouse navigation and picking out of the app. 2. Add a small original TMX/TSX/PNG fixture with relative asset paths and a fixture property; retain upstream attribution without copying production assets. 3. Add a parser regression test, document how to launch and inspect the native render, then run the required format, check, clippy, test, release, context, and native smoke checks.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Results:
- The thin main configures the native window and nearest image sampling, then adds a focused WorldPlugin. The plugin registers the pinned Tiled plugin, exports the FixtureMarker schema under target/, and loads the fixture with a centered TilemapAnchor. No mouse navigation or picking code was added.
- The original disposable finite map, external TSX, and PNG tileset live under assets/fixtures/. The parser regression test loads the TMX through the pinned tiled loader and checks dimensions, local tileset resolution, and the reflected fixture property.
- Native smoke: RUST_LOG=info cargo run --locked opened the Feature Labyrinth window on the Apple M5 Max Metal renderer. The Tiled MapCreated observer logged exactly: Loaded Tiled fixture: disposable. No loader errors were emitted.
- A screenshot attempt with screencapture -x failed with: could not create image from display. No screenshot was captured; manual startup and MapCreated logs are the available native evidence.
- cargo fmt --all, cargo check --locked, cargo clippy --workspace --all-targets --all-features -- -D warnings, cargo test --workspace --locked (1 passed), cargo build --release --no-default-features --locked, and just context all succeeded.
- Asset inventory contains only the original .gitkeep and the new assets/fixtures files. No production maps were created or modified.
- Attribution identifies the MIT bevy_ecs_tiled demo_topdown reference; upstream source and artwork were not copied.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Adapted the bootstrap to a thin Bevy main and focused Tiled world plugin, added a reflected fixture property and a disposable local TMX/TSX/PNG fixture, documented startup, and added a parser regression test. Native startup reached the Metal renderer and opened the app window; the MapCreated observer logged the fixture property. Formatting, check, clippy, tests, release build, and context refresh passed. No production maps were touched. Screenshot capture was unavailable because screencapture could not access the display.
<!-- SECTION:FINAL_SUMMARY:END -->
