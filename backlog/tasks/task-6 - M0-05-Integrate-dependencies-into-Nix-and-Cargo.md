---
id: TASK-6
title: M0-05 - Integrate dependencies into Nix and Cargo
status: To Do
assignee: []
created_date: '2026-12-11T22:09:35Z'
labels:
  - seed-M0-05
  - priority-P0
  - owner-agent
  - E-01
  - E-02
  - E-04
milestone: m-0
dependencies:
  - TASK-5
documentation:
  - requirements.md
  - README.md
priority: high
type: task
ordinal: 5000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M0-05
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M0-02
Requirement references: E-01, E-02, E-04

Implementation steps:
- Add only required Tiled integration dependencies and Tiled editor if missing.
- preserve existing Rust/Bevy pins.
- update lockfiles deliberately.

Requirement context:
- `E-01` (P0/C): Rust 1.100.1, Bevy 0.20.1 per existing template; 2D first, local assets. No silent version migration.
- `E-02` (P0/C): Nix flake defines development dependencies; preserve existing tooling and lockfiles. Tiled editor available through Nix if absent.
- `E-04` (P0/D): Pin compatible dependency release/revision, verify one Bevy version in dependency tree; prior candidate range bevy_ecs_tiled 0.14-0.16 is not a build result.

Verification / expected evidence: cargo tree, cargo metadata, tool version and lockfile diff.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 One Bevy version in resolved graph.
- [ ] #2 Tiled available in Nix.
- [ ] #3 locked dependency resolution and check succeed or explicit blocker raised.
<!-- AC:END -->
