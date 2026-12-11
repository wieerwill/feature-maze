---
id: TASK-44
title: M2-15 - Implement player HUD
status: To Do
assignee: []
created_date: '2026-12-11T22:11:11Z'
labels:
  - seed-M2-15
  - priority-P0
  - owner-agent
  - U-01
  - U-02
milestone: m-2
dependencies:
  - TASK-37
  - TASK-31
  - TASK-25
documentation:
  - requirements.md
  - README.md
priority: high
type: task
ordinal: 43000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M2-15
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M2-07
Requirement references: U-01, U-02

Implementation steps:
- Anchor Witch bottom-left and Druid bottom-right.
- show stable label, ability color/text, mana, movement arrows and actual cast/interact bindings.
- read runtime state only.

Requirement context:
- `U-01` (P0/C): Bottom-left and bottom-right player HUDs show current abilities with colors, and full control mappings with arrows/colors. Support up to four ability indicators later.
- `U-02` (P0/D): Show stable character label, mana, action bindings; use labels as well as color for readability.

Verification / expected evidence: Compare HUD to actual actions in all input modes.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 HUD matches current mappings immediately after exchange.
- [ ] #2 readable without color alone.
- [ ] #3 no clipping on resize.
<!-- AC:END -->
