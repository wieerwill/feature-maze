---
id: TASK-117
title: Remove unused movement transforms
status: In Progress
assignee:
  - '@codex'
created_date: '2026-12-28T14:15:44Z'
updated_date: '2026-12-28T14:16:32Z'
labels: []
dependencies: []
ordinal: 119000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Level authors can only trigger full inversion and spell exchange. The user wants unused feature code removed.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Remove single-axis flips and quarter turns from code, tests and current documentation.
- [ ] #2 Keep standard controls, level reset, inversion, ability exchange and HUD behavior covered.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Remove four unused transforms. Exercise normal and reversed controls and both registered features in input, transaction and HUD tests. Align docs, run Rust checks and verify the feature keys and reset in a local game.
<!-- SECTION:PLAN:END -->
