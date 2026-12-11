---
id: TASK-55
title: M3-07 - Audit requirements and sign off MVP
status: To Do
assignee: []
created_date: '2026-12-11T22:11:37Z'
labels:
  - seed-M3-07
  - priority-P0
  - owner-agent
  - G-04
  - G-05
  - G-08
  - E-09
  - E-10
  - E-11
  - E-13
milestone: m-3
dependencies:
  - TASK-54
documentation:
  - requirements.md
  - README.md
priority: high
type: task
ordinal: 54000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M3-07
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M3-03
Requirement references: G-04, G-05, G-08, E-09, E-10, E-11, E-13

Implementation steps:
- Review every P0 requirement against evidence.
- run fmt/check/clippy/test, locked release build and just context.
- inspect English text and preserved tooling.
- obtain human approval.

Requirement context:
- `G-04` (P0/C): MVP contains one complete manually authored level, two players, movement, collision, camera, abilities, mana, feature triggers, checkpoint activation, HUD and goal.
- `G-05` (P0/C): No enemies, countdown, final graphics or full death/restore required for MVP. Do not let optional work delay core testing.
- `G-08` (P0/C): All code, identifiers, comments, documentation, tasks and user-facing text in English.
- `E-09` (P0/C): After Rust edits run `cargo fmt --all`, `cargo check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` in order. Quote exact failures.
- `E-10` (P0/D): Add unit/regression tests, run `cargo test`, locked release build `cargo build --release --no-default-features --locked`, refresh `just context`.
- `E-11` (P0/D): Native desktop first; WASM later if required by submission. Test browser gamepad, fullscreen gesture and asset loading before claiming support.
- `E-13` (P0/C): Preserve existing `justfile`, OpenCode config, docs/ai references, optional Caveman/Ponytail/pixel-art skills, generated ignored AI context, optional host Llama scripts, assets shell and VS Code tasks.

Verification / expected evidence: Traceability matrix, exact command outcomes and human gate decision.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.

## M4 - Post-MVP game loop

**Exit gate:** M4-09. Approved restore, progression and menu scope verified; scoring and hazards conditional.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Every P0 has Pass/Fail/Not Tested and evidence.
- [ ] #2 no false pass.
- [ ] #3 no P1 before approval.
<!-- AC:END -->
