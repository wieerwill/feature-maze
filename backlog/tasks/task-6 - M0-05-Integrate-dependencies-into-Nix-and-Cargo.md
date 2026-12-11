---
id: TASK-6
title: M0-05 - Integrate dependencies into Nix and Cargo
status: Done
assignee:
  - '@codex'
created_date: '2026-12-11T22:09:35Z'
updated_date: '2026-12-11T22:50:33Z'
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
modified_files:
  - Cargo.toml
  - Cargo.lock
  - flake.nix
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
- [x] #1 One Bevy version in resolved graph.
- [x] #2 Tiled available in Nix.
- [x] #3 locked dependency resolution and check succeed or explicit blocker raised.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Pin bevy_ecs_tiled 0.16.0 with render, png, and user_properties only. Provide Tiled 1.12.2 through nixpkgs on Linux and a checksum-pinned official macOS 13+ archive in the Nix shell.
2. Resolve and inspect Cargo.lock while preserving Rust 1.100.1 and Bevy 0.20.1.
3. Verify locked metadata, the resolved Bevy version, the Nix Tiled executable, and the required Cargo checks.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Results:
- Added bevy_ecs_tiled 0.16.0 with default features disabled and render, png, user_properties enabled. Cargo.lock adds compatible Tiled and bevy_ecs_tilemap dependencies; Bevy stays at 0.20.1 and Rust stays at 1.100.1.
- Nix Linux shell uses tiled from the locked nixpkgs input. Nix macOS shell builds Tiled 1.12.2 from the official universal macOS 13+ archive with SHA-256 75712ec3a892701a9b2b7a12e44d636a1dbbe4caa6bb8bba729e697bd8a80433. The package was built on this aarch64-darwin host; tiled --version returned Tiled 1.12.2.
- cargo metadata --locked --format-version 1 succeeded. cargo tree --workspace reported only bevy v0.20.1.
- cargo fmt --all, cargo check --locked, cargo clippy --workspace --all-targets --all-features -- -D warnings, and cargo test --workspace --locked succeeded. The workspace currently contains 0 tests.
- Cargo reports bevy_ecs_tiled as unused because runtime map integration is outside this task and follows in TASK-7.
- No production levels were created or modified.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Pinned the audited Tiled integration crate, added platform-appropriate Tiled packaging to the existing Nix shell, and updated Cargo.lock without changing the Rust or Bevy pins. Locked metadata and dependency checks, Tiled 1.12.2 on this macOS host, formatting, check, clippy, and workspace tests all passed. The test suite currently has 0 tests; the crate is expected to be unused until TASK-7.
<!-- SECTION:FINAL_SUMMARY:END -->
