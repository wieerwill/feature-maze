---
id: TASK-90
title: Render destructibles from Tiled decoration tiles
status: In Progress
assignee:
  - '@codex'
created_date: '2026-12-12T22:39:09Z'
updated_date: '2026-12-12T22:50:22Z'
labels: []
dependencies: []
ordinal: 92000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Level authors need tile art that disappears with the obstacle.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Only the decoration cells covered by a destroyed obstacle disappear.
- [ ] #2 The fixture shows tile art without a destructible rectangle and reload restores it.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Paint fixture decoration cells, connect their visibility to destruction, and verify removal and reload.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
All 142 workspace tests passed, including authored decoration visibility and sprite-free destructibles. Formatting, check, strict Clippy and context refresh succeeded. In-game visual reset check remains pending.
<!-- SECTION:NOTES:END -->
