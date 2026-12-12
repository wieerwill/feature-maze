---
id: TASK-29
title: M1-21 - Movement milestone review
status: Done
assignee:
  - '@codex'
created_date: '2026-12-11T22:10:33Z'
updated_date: '2026-12-12T12:31:25Z'
labels:
  - seed-M1-21
  - priority-P0
  - owner-agent
  - I-01
  - I-03
  - W-01
  - W-02
  - W-03
  - W-04
  - W-05
  - W-06
  - W-07
milestone: m-1
dependencies:
  - TASK-27
  - TASK-28
  - TASK-14
documentation:
  - requirements.md
  - README.md
modified_files:
  - README.md
  - assets/demo_topdown
  - assets/demo_topdown/LICENSE-MIT
  - assets/demo_topdown/README.md
  - assets/demo_topdown/demo_topdown.tiled-project
  - assets/demo_topdown/highlight.wesl
  - assets/demo_topdown/house.tmx
  - assets/demo_topdown/kenney_sokoban-pack/License.txt
  - assets/demo_topdown/kenney_sokoban-pack/Tilesheet/sokoban_tilesheet.png
  - assets/demo_topdown/outdoor.tmx
  - assets/demo_topdown/tilesets/sokoban.tsx
  - assets/fixtures/README.md
  - assets/fixtures/level-scroll.tmx
  - assets/fixtures/starter.tmx
  - assets/fixtures/starter.tsx
  - assets/tilesets/README.md
  - assets/tilesets/LICENSE-CC0.txt
  - assets/tilesets/sokoban-32.png
  - assets/tilesets/sokoban-32.tsx
  - src/camera.rs
  - src/player/mod.rs
  - src/world.rs
  - src/world/level.rs
  - src/world/lifecycle.rs
  - src/input/pause.rs
priority: high
type: task
ordinal: 28000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M1-21
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M1-08
Requirement references: I-01, I-03, W-01, W-02, W-03, W-04, W-05, W-06, W-07

Implementation steps:
- Run fixture with two players through solids, exclusive paths, camera extremes and pause.
- record hardware gaps and handoff status.

Requirement context:
- `I-01` (P0/C): Exactly two local players: Witch and Druid. Character identity remains stable in the world. Controller-to-character binding never swaps.
- `I-03` (P0/C): Supported configurations only: two gamepads, one gamepad plus keyboard, or two players on one keyboard. No network multiplayer.
- `W-01` (P0/C): Equal movement speed; players collide with each other and solid obstacles.
- `W-02` (P0/C): Witch can traverse chasm areas that Druid cannot; Druid can traverse tunnel areas that Witch cannot. These are intrinsic identity permissions, not swapped spell slots.
- `W-03` (P0/C): Fixed world width, variable level height; left/right boundaries cannot be crossed. Backtracking south is always possible.
- `W-04` (P0/C): Shared camera scrolls vertically in both directions; both characters remain visible with margin. No horizontal scrolling or split-screen.
- `W-05` (P0/C): Camera follows midpoint with northward bias: when side by side, players appear slightly below screen center to reveal upcoming terrain.
- `W-06` (P0/C): At maximum vertical separation, block movement farther apart but allow movement toward each other. Do not drag or teleport either player.
- `W-07` (P0/C): Fullscreen, scalable 16:9 viewport; use entire 16:9 display.

Verification / expected evidence: Video or test notes, automated results, human review.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.

## M2 - Core feature gameplay

**Exit gate:** M2-19. Complete feature loop on disposable fixture with mana, projectiles, swaps, traps, checkpoints, HUD and goal.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 M1 gate passed on fixture.
- [x] #2 all movement invariants verified or explicit blocker.
- [x] #3 no combat required.
- [x] #4 The disposable gameplay fixture uses the licensed demo tileset, 32x40 map data, layered visuals and gameplay objects, southern spawns, northern routes, and enough height for vertical camera follow.
- [x] #5 The demo_topdown folder and starter.tmx/starter.tsx are removed, level-schema.tmx and its tileset remain test-only, and level-scroll.tmx is the sole game map used for the lobby preview and default gameplay level.
- [x] #6 From gameplay, Escape opens the pause screen; while paused, Escape exits the application and Space resumes play.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Inspect the upstream house map structure and the current co-op schema, preserving the existing production-map boundary.
2. Add a 32px derivative of the licensed Kenney atlas, an external co-op tileset, and adjacent CC0 provenance.
3. Create a 32-column, 40-row disposable gameplay fixture with layered ground, decoration, collision, traversal, and gameplay data; place both starts in the south and routes toward a north goal.
4. Load the new fixture in the game and prevent the starter preview map from overlapping gameplay.
5. Add automated checks for the fixture dimensions, relative assets, parsed objects, collision/traversal behavior, and camera scrolling.
6. Run the required Nix checks, inspect the map in Tiled, launch the game, and record acceptance evidence and remaining human review limits.

7. Remove the archived upstream demo_topdown asset folder after updating provenance to point to the source repository and retaining the CC0 license beside the derived atlas.

8. Remove the starter map and tileset, retain level-schema.tmx and its tileset for parser tests only, and use level-scroll.tmx for the lobby preview and default gameplay load.

9. Update the quickstart and fixture documentation, then verify no runtime references to removed assets remain and rerun the Nix validation sequence.

10. Change paused input so Escape exits the application, Space resumes, and the first Escape from gameplay still opens the pause screen; update all pause overlay instructions.

11. Add a regression test for the paused Escape exit message, then run the required Nix verification and record the result.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Review evidence: TASK-20 through TASK-28 prerequisites are complete. Latest full required Nix sequence passed with 51 tests, including independent movement, static/world and player collision, character-only traversal, fixed fullscreen viewport, camera feasibility and edge behavior, joint movement limits, simulated gamepad disconnect, explicit same-slot rejoin, neutral resume gating, and paused virtual time. User confirmed 16:9 fullscreen fills the display; F11 toggle is nonessential and removed. Hardware controller unplug/reconnect and a full human fixture playthrough remain unverified. M1 acceptance is pending human review; no M2 work started.

User-reported runtime startup panic fixed: the camera follow system now uses disjoint camera/player Transform queries. Regression test initializes the system with both entity types. Required Nix sequence passes with 52 tests, and cargo run remains active without the B0001 panic. M1 human acceptance remains pending.

Gate review refresh (2026-12-12): Inspected requirements I-01, I-03, W-01 through W-07 and the current player, camera, pause, level-geometry, and fixture code. In nix develop, cargo fmt --all, cargo check --locked, cargo clippy --workspace --all-targets --all-features -- -D warnings, and cargo test --workspace --locked all passed; 52 tests passed. Coverage includes wall/world bounds, player contact and retreat, character-specific traversal, outward camera separation limits, north-biased framing, 16:9 viewport sizing, pause/rejoin state, and fixture parsing. The movement unit tests use explicit CollisionGeometry; they do not execute a full interactive playthrough on the loaded fixture.

Runtime check: nix develop -c cargo run stayed active for about 14 seconds without a startup panic. The host logged: "Can't select current monitor on window creation or cannot find current monitor!" The process was stopped with Ctrl-C. The user previously confirmed the fullscreen fixture fills a 16:9 display; F11 switching is nonessential.

Acceptance review: AC #1 is unchecked because the required human end-to-end fixture walkthrough through solids, exclusive paths, camera extremes, and pause has not been completed. AC #2 remains satisfied by automated movement coverage plus explicit hardware limitations: physical gamepad modes and unplug/rejoin remain unverified. AC #3 remains satisfied; combat is outside M1 scope. Await human M1 gate review before starting M2.

Map expansion (2026-12-12): Added a 32px nearest-neighbor derivative of the Kenney Sokoban CC0 atlas with the license copied beside the source and derivative. Added the disposable 32x40 level-scroll.tmx with Ground and Decoration tile layers plus Collision, Traversal, and Gameplay object layers, south starts, north goal, example obstacles, and character-only routes. The runtime now loads this fixture for gameplay and removes the lobby preview on transition. Verified in the pinned Nix shell: cargo fmt --all, cargo check --locked, clippy with -D warnings, and cargo test --workspace --locked (58 passed); Tiled 1.12.2 opened and exported the fixture as 32x40 with all five expected layers and one local tileset; just context passed. AC #4 is verified. Full human walkthrough of the fixture and M1 gate acceptance remain pending.

Default-level cleanup (2026-12-12): Removed the local demo_topdown asset folder and starter.tmx/starter.tsx. Updated source attribution to the pinned upstream image URL and kept the copied CC0 license beside the 32px derivative. The lobby preview and gameplay config now share level-scroll.tmx as the default. level-schema.tmx and level-schema.tsx remain test-only; starter.png remains only as the schema tileset image. Verified: cargo fmt --all, cargo check --locked, clippy with -D warnings, and cargo test --workspace --locked (57 passed); Tiled 1.12.2 opened and exported the 32x40 map with five expected layers and one tileset; just context passed; cargo run stayed active after startup. Runtime logged non-fatal unknown-property warnings for level_id, initial_preset_id, and character, plus the host monitor-selection warning. AC #5 is verified. Human M1 walkthrough and gate acceptance remain pending.

Pause exit behavior (2026-12-12): Escape still pauses from gameplay. While paused, Escape writes Bevy AppExit::Success immediately; Space remains the resume key and the neutral-control gate remains in effect. Updated the manual, disconnected-gamepad, and rejoined-gamepad pause messages. The user confirmed the first Escape opens pause; regression tests confirm the paused Escape exit message, Space resume transition, and prompt text. Required Nix sequence passed with 60 tests; just context passed. AC #6 is verified. Full manual M1 fixture walkthrough remains pending under AC #1.

Human review sign-off (2026-12-12): The user confirmed that the M1 gate passed. This satisfies AC #1 and authorizes starting Milestone 2.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
M1 movement gate passed by human review. The movement, collision, traversal, camera, pause, and fixture criteria are recorded as verified, with hardware and full-playthrough limitations retained in the notes. Proceeding to M2.
<!-- SECTION:FINAL_SUMMARY:END -->
