---
id: TASK-8
title: M0-07 - Starter milestone review
status: To Do
assignee: []
created_date: '2026-12-11T22:09:40Z'
labels:
  - seed-M0-07
  - priority-P0
  - owner-agent
  - E-01
  - E-02
  - E-03
  - E-04
  - E-09
milestone: m-0
dependencies:
  - TASK-3
  - TASK-7
documentation:
  - requirements.md
  - README.md
priority: high
type: task
ordinal: 7000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M0-07
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M0-03
Requirement references: E-01, E-02, E-03, E-04, E-09

Implementation steps:
- Review dependency graph, reproducibility, source attribution and starter diff.
- run baseline verification again.

Requirement context:
- `E-01` (P0/C): Rust 1.100.1, Bevy 0.20.1 per existing template; 2D first, local assets. No silent version migration.
- `E-02` (P0/C): Nix flake defines development dependencies; preserve existing tooling and lockfiles. Tiled editor available through Nix if absent.
- `E-03` (P0/C): Use upstream `bevy_ecs_tiled/examples/demo_topdown` as starter. Adapt loading and properties; replace single-player mouse navigation and camera.
- `E-04` (P0/D): Pin compatible dependency release/revision, verify one Bevy version in dependency tree; prior candidate range bevy_ecs_tiled 0.14-0.16 is not a build result.
- `E-09` (P0/C): After Rust edits run `cargo fmt --all`, `cargo check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` in order. Quote exact failures.

Verification / expected evidence: Locked build/check logs and gate record.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.

## M1 - World and two-player movement

**Exit gate:** M1-21. Two independent characters walk, collide, traverse exclusive terrain and remain visible; Tiled contract handed off.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 M0 gate evidence complete.
- [ ] #2 unresolved compatibility blocks downstream.
- [ ] #3 human review recorded.
<!-- AC:END -->
