---
id: TASK-61
title: 'M4-06 - Human: approve scoring policy'
status: Done
assignee: []
created_date: '2026-12-11T22:11:52Z'
updated_date: '2026-12-19T19:06:45Z'
labels:
  - seed-M4-06
  - priority-P1
  - owner-human
  - U-08
milestone: m-4
dependencies:
  - TASK-55
documentation:
  - requirements.md
  - README.md
priority: medium
type: task
ordinal: 60000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M4-06
Priority: P1
Owner: Human
Legacy parent: M4-04
Requirement references: U-08

Implementation steps:
- Decide metric, ties, persistence, rank eligibility and victory/death treatment.
- document examples before coding.

Requirement context:
- `U-08` (P1/O): Score metric, ties, persistence and victory/death ranking not decided.

Verification / expected evidence: Approved decision and sample rankings.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Explicit human decision recorded.
- [x] #2 no invented scoring rules.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Record the scoring policy approved by the user for the victory screen.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Approved in chat. Every submitted Level 1 full victory counts, including repeat team names. Rank by ascending whole TOTAL seconds including retries, earlier submissions first for ties. Example in submission order Fox 75, Oak 70, Fox 70, Bee 80 ranks Oak, Fox (70), Fox (75), Bee. Show top three plus current rank. No deaths, incomplete runs or later starts. Save locally per device/browser. Team names up to 20 characters.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
User approved the scoring policy and local storage. Sample ranking recorded in notes.
<!-- SECTION:FINAL_SUMMARY:END -->
