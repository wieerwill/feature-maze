---
id: TASK-1
title: Make the copied Tiled demo runnable
status: In Progress
assignee:
  - '@codex'
created_date: '2026-12-11T20:20:18Z'
updated_date: '2026-12-12T10:26:14Z'
labels: []
dependencies: []
modified_files:
  - Cargo.toml
  - Cargo.lock
  - src/main.rs
  - README.md
  - src/README.md
  - assets/demo_topdown
  - exports/.gitignore
ordinal: 1000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
cargo run fails because the copied top-down example has no declared Tiled dependency and assets are absent. Resolve the dependencies and runtime resources while keeping Bevy 0.20.1.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Demo dependencies and feature declarations compile with Bevy 0.20.1
- [ ] #2 Required local demo assets and matching reflected property paths are present
- [ ] #3 Run formatting, cargo check, clippy, and attempt cargo run; record any environment limitations
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Declare the dependencies and existing optional features compatible with Bevy 0.20.1. 2. Restore matching upstream demo assets and align reflected property paths with this crate. 3. Update run instructions, run required checks, and launch the app.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Declared bevy_ecs_tiled 0.16.1 with user_properties and optional bevy-inspector-egui 0.38, wired debug/wasm features, restored upstream assets and licenses, updated reflected property paths and README run instructions. Asset reference/type validation passed. cargo check and all-feature clippy passed; final validation and launch pending.

Final cargo fmt --all, cargo check, cargo clippy --workspace --all-targets --all-features -- -D warnings, git diff --check, and XML/JSON asset reference validation all pass. Restored exports directory via an ignore file so startup can write the generated Tiled types without tracking it. cargo run is rebuilding affected dependencies.

Imported from origin/main during the feature-labyrinth merge. This is the standalone mouse-driven demo task and is superseded by the co-op M0/M1 implementation and its own task history. The upstream maps, tileset, shader, and required licenses are retained under assets/demo_topdown as reference assets, but the upstream demo modules are excluded because they conflict with the co-op controls and architecture. The running game keeps bevy_ecs_tiled pinned at 0.16.0.
<!-- SECTION:NOTES:END -->
