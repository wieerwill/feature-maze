---
id: TASK-69
title: M5-05 - Final release regression and submission readiness
status: To Do
assignee: []
created_date: '2026-12-11T22:12:11Z'
labels:
  - seed-M5-05
  - priority-P1
  - owner-agent
  - G-08
  - E-10
  - E-11
milestone: m-5
dependencies:
  - TASK-67
documentation:
  - requirements.md
  - README.md
priority: medium
type: task
ordinal: 68000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M5-05
Priority: P1
Owner: Agent (human review/hardware where required)
Legacy parent: M5-03
Requirement references: G-08, E-10, E-11

Implementation steps:
- Freeze selected scope.
- include all approved release tasks as actual dependencies.
- run final human playthrough, controls, credits, package and known-limitations review.
- reserve submission buffer.

Requirement context:
- `G-08` (P0/C): All code, identifiers, comments, documentation, tasks and user-facing text in English.
- `E-10` (P0/D): Add unit/regression tests, run `cargo test`, locked release build `cargo build --release --no-default-features --locked`, refresh `just context`.
- `E-11` (P0/D): Native desktop first; WASM later if required by submission. Test browser gamepad, fullscreen gesture and asset loading before claiming support.

Verification / expected evidence: Release manifest, test matrix and final sign-off.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.

## 3. Requirement-to-task index

This index is a planning map, not verification evidence. Actual CLI IDs and test results must be recorded in the ledger.

| Requirement | Seed tasks |
|---|---|
| G-01 | M3-05 |
| G-02 | M3-05, M5-02 |
| G-03 | M1-12, M3-01, M5-01 |
| G-04 | M2-19, M3-06, M3-07 |
| G-05 | M3-06, M3-07, M4-08 |
| G-06 | M3-05 |
| G-07 | M4-04 |
| G-08 | M3-07, M5-05 |
| I-01 | M1-01, M1-07, M1-12, M1-21 |
| I-02 | M1-07, M3-04 |
| I-03 | M1-07, M1-21, M3-04 |
| I-04 | M1-08, M3-04 |
| I-05 | M1-09, M1-10, M2-12 |
| I-06 | M1-02, M1-20, M3-04 |
| I-07 | M1-07, M1-09 |
| I-08 | M1-08, M1-09, M1-20, M3-04 |
| I-09 | M1-11, M2-08 |
| I-10 | M1-11, M2-08 |
| W-01 | M1-12, M1-13, M1-14, M1-16, M1-21 |
| W-02 | M1-01, M1-15, M1-21 |
| W-03 | M1-14, M1-21 |
| W-04 | M1-18, M1-19, M1-21 |
| W-05 | M1-18, M1-21 |
| W-06 | M1-19, M1-21 |
| W-07 | M1-17, M1-21 |
| W-08 | M1-17, M1-18 |
| W-09 | M1-13, M1-14, M1-16, M1-19 |
| A-01 | M1-01, M2-01 |
| A-02 | M2-04, M2-05 |
| A-03 | M1-13, M2-03, M2-04 |
| A-04 | M2-02, M2-19 |
| A-05 | M2-02 |
| A-06 | M2-06 |
| A-07 | M2-03, M2-04, M2-06 |
| A-08 | M2-02, M2-08, M2-13 |
| A-09 | M1-13, M2-03 |
| F-01 | M1-04, M2-07, M2-09, M2-10 |
| F-02 | M2-07, M2-08 |
| F-03 | M2-07, M2-08 |
| F-04 | M1-10, M2-08 |
| F-05 | M1-04, M2-01, M2-07, M2-08, M3-02 |
| F-06 | M2-10 |
| F-07 | M2-12 |
| F-08 | M2-14, M2-19 |
| F-09 | M2-13, M2-19 |
| F-10 | M1-10, M2-07 |
| F-11 | M2-08, M2-09 |
| F-12 | M2-13 |
| F-13 | M2-19, M3-03 |
| L-01 | M1-03, M3-01 |
| L-02 | M1-15, M3-01, M3-03 |
| L-03 | M3-01, M3-03 |
| L-04 | M3-01 |
| L-05 | M3-01, M3-03 |
| L-06 | M2-16 |
| L-07 | M1-03, M1-04, M1-05, M3-02 |
| L-08 | M1-03, M1-05, M1-06, M2-05, M3-02 |
| L-09 | M1-03, M1-04, M3-02 |
| L-10 | M0-06, M1-03 |
| S-01 | M2-11 |
| S-02 | M2-11, M2-12 |
| S-03 | M4-01, M4-02, M4-09 |
| S-04 | M4-03, M4-09 |
| S-05 | M4-02, M4-09 |
| S-06 | M4-01, M4-02, M4-03 |
| S-07 | M4-04, M4-09 |
| S-08 | M1-06, M2-17 |
| U-01 | M2-15, M3-05 |
| U-02 | M2-15 |
| U-03 | M1-20 |
| U-04 | M2-16, M2-17 |
| U-05 | M4-05 |
| U-06 | M4-05 |
| U-07 | M4-07 |
| U-08 | M4-06, M4-07 |
| U-09 | M1-20 |
| E-01 | M0-01, M0-03, M0-05, M0-07 |
| E-02 | M0-01, M0-03, M0-05, M0-07 |
| E-03 | M0-04, M0-06, M0-07 |
| E-04 | M0-04, M0-05, M0-07 |
| E-05 | M0-06, M1-01, M1-02, M1-06, M5-01 |
| E-06 | M1-01, M1-02 |
| E-07 | M0-01, M0-02 |
| E-08 | M0-02 |
| E-09 | M0-03, M0-07, M3-06, M3-07 |
| E-10 | M3-06, M3-07, M5-03, M5-05 |
| E-11 | M3-07, M5-03, M5-04, M5-05 |
| E-12 | M2-18 |
| E-13 | M0-01, M0-03, M3-07 |

## 4. Legacy migration index

| Original bootstrap task | Replacement seed tasks |
|---|---|
| M0-01 | M0-01, M0-02, M0-03 |
| M0-02 | M0-04, M0-05 |
| M0-03 | M0-06, M0-07 |
| M1-01 | M1-01, M1-02 |
| M1-02 | M1-03, M1-04, M1-05, M1-06 |
| M1-03 | M1-07 |
| M1-04 | M1-08, M1-09, M1-10, M1-11 |
| M1-05 | M1-12, M1-13 |
| M1-06 | M1-14, M1-15, M1-16 |
| M1-07 | M1-17, M1-18, M1-19 |
| M1-08 | M1-20, M1-21 |
| M2-01 | M2-01, M2-02, M2-03 |
| M2-02 | M2-04, M2-05, M2-06 |
| M2-03 | M2-07, M2-08, M2-09 |
| M2-04 | M2-10 |
| M2-05 | M2-11, M2-12 |
| M2-06 | M2-13, M2-14 |
| M2-07 | M2-15 |
| M2-08 | M2-16, M2-17 |
| M2-09 | M2-18, M2-19 |
| M3-01 | M3-01 |
| M3-02 | M3-02, M3-03 |
| M3-03 | M3-04, M3-05, M3-06, M3-07 |
| M4-01 | M4-01, M4-02, M4-03 |
| M4-02 | M4-04 |
| M4-03 | M4-05 |
| M4-04 | M4-06, M4-07 |
| M4-05 | M4-08, M4-09 |
| M5-01 | M5-01, M5-02 |
| M5-02 | M5-03, M5-04 |
| M5-03 | M5-05 |

## 5. Open decisions and release constraints

Use the open-decision table in `requirements.md` and tuning values in `README.md`. In particular: Q28 bounce ambiguity (provisional one reflection); exact action keys; collision sizes, deadzone, interaction range and speed; camera margin and edge padding; slow-motion overlap policy; simultaneous feature conflicts; projectile lifetime; checkpoint fallback and safe paired spawn; highscore policy; target platform. Record decisions in CLI before changing confirmed behavior. Production map and hardware availability remain external dependencies.

MVP is M0-M3 only. After M3 approval, select P1 tasks explicitly; M5 final gate must depend on every selected release task, not unapproved optional work. No server setup, network multiplayer or deployment infrastructure is in scope.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Selected release scope passes.
- [ ] #2 no known release blocker.
- [ ] #3 untested platforms listed.
- [ ] #4 human approval recorded.
<!-- AC:END -->
