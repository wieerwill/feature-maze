---
id: TASK-4
title: M0-03 - Verify Nix baseline
status: To Do
assignee: []
created_date: '2026-12-11T22:09:30Z'
labels:
  - seed-M0-03
  - priority-P0
  - owner-agent
  - E-01
  - E-02
  - E-09
  - E-13
milestone: m-0
dependencies:
  - TASK-2
documentation:
  - requirements.md
  - README.md
priority: high
type: task
ordinal: 3000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M0-03
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M0-01
Requirement references: E-01, E-02, E-09, E-13

Implementation steps:
- Enter existing dev shell.
- check Rust, Cargo, backlog, just and platform prerequisites.
- run inherited checks before changing dependencies.

Requirement context:
- `E-01` (P0/C): Rust 1.100.1, Bevy 0.20.1 per existing template; 2D first, local assets. No silent version migration.
- `E-02` (P0/C): Nix flake defines development dependencies; preserve existing tooling and lockfiles. Tiled editor available through Nix if absent.
- `E-09` (P0/C): After Rust edits run `cargo fmt --all`, `cargo check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` in order. Quote exact failures.
- `E-13` (P0/C): Preserve existing `justfile`, OpenCode config, docs/ai references, optional Caveman/Ponytail/pixel-art skills, generated ignored AI context, optional host Llama scripts, assets shell and VS Code tasks.

Verification / expected evidence: Capture commands, exit codes and baseline build output.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Exact baseline failures recorded.
- [ ] #2 no silent version changes.
- [ ] #3 existing optional tools remain available as documented.
<!-- AC:END -->
