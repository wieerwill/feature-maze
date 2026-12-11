---
id: TASK-2
title: M0-01 - Audit repository baseline
status: To Do
assignee: []
created_date: '2026-12-11T22:04:53Z'
updated_date: '2026-12-11T22:08:32Z'
labels:
  - seed-M0-01
  - priority-P0
  - E-01
  - E-02
  - E-07
  - E-13
  - owner-agent
milestone: m-0
dependencies: []
documentation:
  - requirements.md
  - README.md
priority: high
type: task
ordinal: 1000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M0-01
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M0-01
Requirement references: E-01, E-02, E-07, E-13

Implementation steps:
- Inspect working tree, flake/lock, Cargo manifest/lock, justfile, scripts, AI references and existing tasks.
- Inventory versions and local modifications.
- Do not overwrite unrelated work.

Requirement context:
- E-01: Rust 1.100.1, Bevy 0.20.1 per existing template; 2D first, local assets. No silent version migration.
- E-02: Nix flake defines development dependencies; preserve existing tooling and lockfiles. Tiled editor available through Nix if absent.
- E-07: Agent follows AGENTS.md and README.md, small tasks/diffs, preserves AI context and optional tooling.
- E-13: Preserve justfile, OpenCode config, docs/ai references, optional skills, generated ignored AI context, host Llama scripts, assets shell and VS Code tasks.

Verification / expected evidence: Record git status, tool versions and file inventory.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Baseline report identifies actual tool versions, missing files and existing failures.
- [ ] #2 no unrelated changes.
<!-- AC:END -->
