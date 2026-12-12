---
id: TASK-19
title: M1-11 - Implement release and neutral gating
status: Done
assignee: []
created_date: '2026-12-11T22:10:07Z'
updated_date: '2026-12-12T08:09:16Z'
labels:
  - seed-M1-11
  - priority-P0
  - owner-agent
  - I-09
  - I-10
milestone: m-1
dependencies:
  - TASK-18
documentation:
  - requirements.md
  - README.md
modified_files:
  - src/input/mapping.rs
  - src/input/actions.rs
  - README.md
priority: high
type: task
ordinal: 18000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M1-11
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M1-04
Requirement references: I-09, I-10

Implementation steps:
- Track mapping revision and held physical controls.
- clear pending intents on revision change.
- gate both devices until relevant release/neutral.
- require fresh action edge.

Requirement context:
- `I-09` (P0/C): Movement and actions held during a feature change must be released before reinterpretation; analog controls must return to neutral.
- `I-10` (P0/D): Conservatively gate all gameplay controls on both devices at exchange; clear stale intents and require fresh action edges.

Verification / expected evidence: Tests for simultaneous held movement/actions and repeated changes.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Held stick, D-pad, key and button cannot act under new mapping.
- [x] #2 fresh input works.
- [x] #3 no stale edge crosses revision.
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Verification: all three criteria have tests. Stick, D-pad, WASD/arrows, and cast/interact buttons hold the two-device gate closed; deadzone and full release unblock it. A later fresh action is accepted. Mapping revision changes clear buffered stale edges; repeated revisions while held keep the gate closed. Required Nix formatting, check, clippy with -D warnings, workspace tests (28 passed), context refresh, and diff check passed. Physical device release behavior remains unverified on hardware.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added mapping revisions, a gate that blocks both players' bound controls until stick neutral/deadzone and all movement/action buttons release, and stale semantic action clearing. Mapped movement stays zero while gated; fresh input passes after neutral. Tests cover stick, D-pad, keyboard movement, action buttons, stale edges, repeated changes, and fresh input. All 28 tests and required Nix checks passed. Physical device behavior remains unverified.
<!-- SECTION:FINAL_SUMMARY:END -->
