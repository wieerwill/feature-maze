---
id: TASK-5
title: M0-04 - Audit pinned upstream starter
status: Done
assignee:
  - '@codex'
created_date: '2026-12-11T22:09:32Z'
updated_date: '2026-12-11T22:39:44Z'
labels:
  - seed-M0-04
  - priority-P0
  - owner-agent
  - E-03
  - E-04
milestone: m-0
dependencies:
  - TASK-4
references:
  - https://docs.rs/crate/bevy_ecs_tiled/0.16.0/source/Cargo.toml.orig
  - https://docs.rs/crate/bevy_ecs_tiled/0.16.0/source/CHANGELOG.md
  - https://docs.rs/crate/bevy_ecs_tiled/0.16.0/source/README.md
  - >-
    https://raw.githubusercontent.com/adrien-bon/bevy_ecs_tiled/v0.16.0/examples/demo_topdown/main.rs
  - >-
    https://raw.githubusercontent.com/adrien-bon/bevy_ecs_tiled/v0.16.0/examples/demo_topdown/navigation.rs
  - https://github.com/adrien-bon/bevy_ecs_tiled/blob/v0.16.0/LICENSE
documentation:
  - requirements.md
  - README.md
modified_files:
  - backlog/tasks/task-5 - M0-04-Audit-pinned-upstream-starter.md
priority: high
type: task
ordinal: 4000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M0-04
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M0-02
Requirement references: E-03, E-04

Implementation steps:
- Inspect demo_topdown source and manifest at a candidate compatible release/commit.
- identify loading, property registration, interaction and lifecycle patterns.
- inventory licenses and assets.

Requirement context:
- `E-03` (P0/C): Use upstream `bevy_ecs_tiled/examples/demo_topdown` as starter. Adapt loading and properties; replace single-player mouse navigation and camera.
- `E-04` (P0/D): Pin compatible dependency release/revision, verify one Bevy version in dependency tree; prior candidate range bevy_ecs_tiled 0.14-0.16 is not a build result.

Verification / expected evidence: Record revision, source paths and license inventory.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Revision and required feature flags documented.
- [x] #2 copied code/assets have provenance.
- [x] #3 incompatible candidate rejected explicitly.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Inspect local Cargo metadata, current source tree, and the task references before selecting any upstream candidate.
2. Compare candidate bevy_ecs_tiled tags for Bevy 0.20 compatibility, demo_topdown availability, feature flags, license, and relevant loading/property/lifecycle patterns.
3. Record the candidate revision, source paths, feature requirements, provenance, and any rejected candidates in this task; do not copy code or assets.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Upstream audit (2026-12-11):
- Candidate: bevy_ecs_tiled v0.16.0 (crate release 0.16.0). Cargo.toml.orig declares bevy and bevy_ecs_tilemap 0.20 with default-features=false, matching this repository's Bevy 0.20.1. The released crate includes examples/demo_topdown/main.rs. Its example requires the user_properties feature; crate defaults are render, png, text, world. No project dependency was added or pinned in Cargo files by this audit.
- Source paths inspected: examples/demo_topdown/main.rs and navigation.rs, Cargo.toml.orig, CHANGELOG.md, README.md, LICENSE reference. The example registers TiledPlugin, configures user-property export/filtering, and separates camera, highlight, interaction, level, navigation, picking, and player modules. Navigation builds a grid from TiledTile entities with a reflected Obstacle component. The crate describes map/layer/tile/object ECS entities, custom properties as components, load lifecycle events/observers, and v0.16 dynamic map updates.
- The example is mouse-grid pathfinding with picking, map switching, and custom material. These are demo behaviors, not suitable gameplay requirements; none will be copied.
- Compatibility rejection: v0.13 is for Bevy 0.19 and lacks the v0.16 demo_topdown; rejected for this Bevy 0.20.1 project. Upstream compatibility table lists bevy_ecs_tiled 0.14-0.16 for Bevy 0.20; 0.16.0 was verified directly against its manifest.
- License/provenance: crate is MIT. Upstream README credits its colored tiles and listed example art as CC0 1.0; no upstream code or assets were copied into this repository. Preserve MIT notice and asset credits if any are copied later.
- Scope limitation: audit only; source selection is documented for M0-05 to integrate and build. No production maps or dependency files were changed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Audited bevy_ecs_tiled v0.16.0 as a Bevy 0.20-compatible candidate. Recorded demo_topdown source paths, user_properties requirement, relevant Tiled loading/property/lifecycle patterns, and MIT/CC0 provenance. Rejected v0.13 as incompatible. No code, assets, dependencies, or production maps were copied or changed.
<!-- SECTION:FINAL_SUMMARY:END -->
