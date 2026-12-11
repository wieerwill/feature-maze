---
id: TASK-5
title: M0-04 - Audit pinned upstream starter
status: To Do
assignee: []
created_date: '2026-12-11T22:09:32Z'
labels:
  - seed-M0-04
  - priority-P0
  - owner-agent
  - E-03
  - E-04
milestone: m-0
dependencies:
  - TASK-4
documentation:
  - requirements.md
  - README.md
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
- [ ] #1 Revision and required feature flags documented.
- [ ] #2 copied code/assets have provenance.
- [ ] #3 incompatible candidate rejected explicitly.
<!-- AC:END -->
