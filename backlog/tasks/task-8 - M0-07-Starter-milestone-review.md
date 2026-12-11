---
id: TASK-8
title: M0-07 - Starter milestone review
status: Done
assignee:
  - '@codex'
created_date: '2026-12-11T22:09:40Z'
updated_date: '2026-12-11T23:20:33Z'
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
- [x] #1 M0 gate evidence complete.
- [x] #2 unresolved compatibility blocks downstream.
- [x] #3 human review recorded.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Review M0 task completion, dependency compatibility, Nix tooling, source attribution, and scoped diff. 2. Rerun locked formatting, build, check, clippy, and test verification in the existing Nix shell. 3. Record verified evidence and human acceptance before entering M1.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
M0 gate review:
- TASK-2 through TASK-7 are Done; their acceptance criteria are all checked. The M0 task list confirms 2/2, 4/4, 3/3, 3/3, 3/3, and 4/4 respectively.
- Reverified in nix develop: Rust/Cargo 1.100.1, Tiled 1.12.2, locked Cargo metadata, and the workspace dependency tree reports only bevy v0.20.1. bevy_ecs_tiled is pinned to 0.16.0; its Tiled and Bevy 0.20 integration builds successfully.
- cargo fmt --all, cargo check --locked, cargo clippy --workspace --all-targets --all-features -- -D warnings, cargo test --workspace --locked (1 passed), cargo build --release --no-default-features --locked, and git diff --check all passed.
- Nix Tiled packaging works on this aarch64-darwin host; the Linux shell selects the locked nixpkgs package. The existing Nix tools and workflow remain in the flake.
- Starter source attribution is retained in README.md and assets/fixtures/README.md. No upstream source/artwork or human-authored production level was copied or modified.
- No unresolved Bevy or Tiled compatibility issue was found. The native app opened and logged the fixture MapCreated property. Screenshot capture is unavailable in this environment (screencapture reported could not create image from display).
- Human review is still required by acceptance criterion 3. Keep M1 blocked at this gate until the user records approval.

User acceptance: the user explicitly granted human acceptance for TASK-8 and the M0 gate. Acceptance criterion 3 is satisfied; M0 is approved to continue into M1.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
M0 technical evidence was reverified: Rust/Cargo 1.100.1, Tiled 1.12.2, only Bevy 0.20.1 in the locked graph, and format, check, clippy, test, release build, metadata, and diff checks passed. User human acceptance for TASK-8 and the M0 gate was recorded; all acceptance criteria are satisfied.
<!-- SECTION:FINAL_SUMMARY:END -->
