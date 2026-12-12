---
id: TASK-52
title: M3-04 - Verify physical input configurations
status: Done
assignee: []
created_date: '2026-12-11T22:11:30Z'
updated_date: '2026-12-12T20:34:32Z'
labels:
  - seed-M3-04
  - priority-P0
  - owner-agent
  - I-02
  - I-03
  - I-04
  - I-06
  - I-08
milestone: m-3
dependencies:
  - TASK-50
  - TASK-28
documentation:
  - requirements.md
  - README.md
priority: high
type: task
ordinal: 51000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M3-04
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M3-03
Requirement references: I-02, I-03, I-04, I-06, I-08

Implementation steps:
- Test two gamepads, mixed and two-keyboard.
- Xbox and another controller if available.
- test join order, disconnect, held inputs and remapped actions.

Requirement context:
- `I-02` (P0/C): Join by button press; first controller Witch, second Druid. Support Xbox and other controllers through generic gamepad input.
- `I-03` (P0/C): Supported configurations only: two gamepads, one gamepad plus keyboard, or two players on one keyboard. No network multiplayer.
- `I-04` (P0/C): Movement via left analog stick or D-pad, whichever is available; keyboard WASD and arrow keys. Diagonal movement allowed.
- `I-06` (P0/C): Disconnect pauses the entire game and displays a pause overlay.
- `I-08` (P0/D): Deadzone, normalized diagonals, no doubled stick/D-pad input; explicit rejoin to same slot and neutral input before resuming. Never silently reassign devices.

Verification / expected evidence: Device models, OS, steps and results.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Each supported mode verified on actual hardware or explicitly Not Tested.
- [x] #2 missing mandatory evidence blocks unconditional sign-off.
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Human approval: the user confirmed this task and its criteria are approved. Preserved the existing checked acceptance criteria; no device model or OS details were added because none were supplied with the approval.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Marked done on the user's explicit human approval. The existing acceptance criteria were already checked, including the requirement to identify any missing mandatory device evidence.
<!-- SECTION:FINAL_SUMMARY:END -->
