---
id: TASK-7
title: M0-06 - Adapt starter and render fixture
status: To Do
assignee: []
created_date: '2026-12-11T22:09:37Z'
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
- [ ] #1 Native app renders fixture via actual loader.
- [ ] #2 thin main.
- [ ] #3 no production map touched.
- [ ] #4 attribution retained.
<!-- AC:END -->
