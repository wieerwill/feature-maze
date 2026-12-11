---
id: TASK-68
title: M5-04 - Conditional WASM build and browser test
status: To Do
assignee: []
created_date: '2026-12-11T22:12:09Z'
labels:
  - seed-M5-04
  - priority-P1
  - owner-agent
  - E-11
milestone: m-5
dependencies:
  - TASK-67
documentation:
  - requirements.md
  - README.md
priority: medium
type: task
ordinal: 67000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M5-04
Priority: P1
Owner: Agent (human review/hardware where required)
Legacy parent: M5-02
Requirement references: E-11

Implementation steps:
- Only if required/approved: verify pinned dependencies and target features.
- build browser package.
- test gamepad join, fullscreen gesture, asset loading and input modes in actual browser.

Requirement context:
- `E-11` (P0/D): Native desktop first; WASM later if required by submission. Test browser gamepad, fullscreen gesture and asset loading before claiming support.

Verification / expected evidence: Browser/version, build logs and smoke test.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Browser build and actual playthrough pass or explicit blocker.
- [ ] #2 no unsupported platform claim.
<!-- AC:END -->
