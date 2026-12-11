---
id: TASK-67
title: M5-03 - Confirm release target and package native build
status: To Do
assignee: []
created_date: '2026-12-11T22:12:07Z'
labels:
  - seed-M5-03
  - priority-P1
  - owner-agent
  - E-11
  - E-10
milestone: m-5
dependencies:
  - TASK-55
documentation:
  - requirements.md
  - README.md
priority: medium
type: task
ordinal: 66000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M5-03
Priority: P1
Owner: Agent (human review/hardware where required)
Legacy parent: M5-02
Requirement references: E-11, E-10

Implementation steps:
- Confirm submission platform with humans.
- build locked release without dev dynamic linking.
- package required local assets and instructions.
- smoke-test on target machine.

Requirement context:
- `E-11` (P0/D): Native desktop first; WASM later if required by submission. Test browser gamepad, fullscreen gesture and asset loading before claiming support.
- `E-10` (P0/D): Add unit/regression tests, run `cargo test`, locked release build `cargo build --release --no-default-features --locked`, refresh `just context`.

Verification / expected evidence: Build command, package contents and target test.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Native package starts from clean location.
- [ ] #2 assets resolve.
- [ ] #3 release cheats unavailable.
<!-- AC:END -->
