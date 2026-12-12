---
id: TASK-55
title: M3-07 - Audit requirements and sign off MVP
status: Done
assignee: []
created_date: '2026-12-11T22:11:37Z'
updated_date: '2026-12-12T21:27:29Z'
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
- [x] #1 Every P0 has Pass/Fail/Not Tested and evidence.
- [x] #2 no false pass.
- [x] #3 no P1 before approval.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Build a traceability matrix for all P0 requirements using repository code, tests, documentation, and existing approved evidence; mark any unmet or untested items explicitly.

Verify the milestone-required commands and preserved project tooling, then request human approval without claiming unverified behavior.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Started the final MVP requirement audit. Will record requirement-by-requirement evidence, verification command outcomes, preserved tooling/English review, and retain the human approval gate until the updated production-map route is manually playtested.

Traceability audit for the current worktree (base bd755b8 plus uncommitted Task-51/54 changes). All P0 requirement IDs are accounted for below; P1 items are not inferred as MVP passes.

PASS - G-03, G-05; I-01, I-05, I-07, I-09, I-10; W-01 through W-09; A-01 through A-05 and A-07 through A-09; F-01 through F-13; L-01 and L-06 through L-10; S-01, S-02, S-08; U-01, U-02, U-04, U-09; E-01 through E-13. Evidence: TASK-49 approved production-map authorship and forest setting; identity, mapping, movement, collision, camera, abilities, features, checkpoint, goal, HUD, reset, parser and lifecycle regression tests under src/; TASK-89 is Done with the direct fullscreen startup and exact-mode regression criteria checked; Rust 1.100.1, Bevy 0.20.1 and bevy_ecs_tiled 0.16.0 verified; cargo tree -d shows one Bevy version; native-only target remains documented and no browser support is claimed; preserved project tooling files are present and untouched. After the latest Rust/map edits: cargo fmt --all, cargo check, cargo clippy --workspace --all-targets --all-features -- -D warnings, cargo test --workspace --locked (142 passed), cargo build --release --no-default-features --locked, Tiled parsing for levels 001-004, just context and git diff --check passed. A brief cargo run loaded without map or asset errors; its log still included current-monitor selection and generic gamepad mapping warnings, plus the known window-destroyed event on Ctrl-C.

NOT TESTED - G-01, G-02, G-04, G-06, G-08; I-02, I-03, I-04, I-06, I-08; A-06; L-02 through L-05; U-03. Evidence/limits: the TASK-53 clean-playthrough approval predates the new gate placements, so completion, current route usability, subjective feedback and duration were not re-collected on this map revision; TASK-52 has human approval, but its record supplies no device/OS details, so physical controller configurations and unplug/rejoin remain Not Tested; the full-repository English/UI review was not completed, though the changed files and task text are English; A-06 remains an unresolved requirements.md choice between disappear and bounce; changed split routes have automated reachability/projectile coverage but no fresh two-human playthrough; controller disconnect tests are simulated, not a documented physical unplug test. These are explicit sign-off blockers, not passes.

Human gate: please review the updated level-001 route in-game with two players, record device/OS and tested input modes, provide timing and qualitative feedback, confirm A-06 behavior, and disposition the remaining English/UI review. The M3 exit gate requires current two-human completion, hardware evidence and human sign-off. No M4 implementation was started; any prior progression work followed the users explicit earlier request, while TASK-56 through TASK-64 remain To Do. No source or project tooling changes were made for this audit.
<!-- SECTION:NOTES:END -->
