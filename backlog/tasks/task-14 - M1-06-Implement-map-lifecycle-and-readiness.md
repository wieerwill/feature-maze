---
id: TASK-14
title: M1-06 - Implement map lifecycle and readiness
status: Done
assignee:
  - '@codex'
created_date: '2026-12-11T22:09:55Z'
updated_date: '2026-12-12T07:48:57Z'
labels:
  - seed-M1-06
  - priority-P0
  - owner-agent
  - L-08
  - S-08
  - E-05
milestone: m-1
dependencies:
  - TASK-13
documentation:
  - requirements.md
  - README.md
modified_files:
  - src/world/lifecycle.rs
priority: high
type: task
ordinal: 13000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M1-06
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M1-02
Requirement references: L-08, S-08, E-05

Implementation steps:
- Wait for assets and validated definition.
- spawn level-owned entities once.
- handle loading failure and cleanup on exit.
- separate authored data from runtime state.

Requirement context:
- `L-08` (P0/D): Validate schema, stable IDs, bounds, spawn count, feature references, trigger area and goal capacity; errors identify map and object.
- `S-08` (P0/D): Debug reset reloads level preset, positions, barriers, triggers, mana and camera while retaining device bindings.
- `E-05` (P0/C): Thin main, focused ECS plugins/systems; components for entity data, resources for shared state, explicit game states and event/message boundaries appropriate to pinned Bevy API. Prefer built-ins.

Verification / expected evidence: Lifecycle integration test and entity counts.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Repeated load/unload has no duplicates.
- [x] #2 invalid map cannot start.
- [x] #3 errors visible.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add a focused world lifecycle resource and state systems that parse and validate the fixture before requesting its Tiled asset.\n2. Wait for asset dependencies, create level-owned object entities once, transition to Playing only after readiness, and report failures while returning to Lobby.\n3. Despawn all level-owned entities on lifecycle exit and cover repeated load/unload, invalid-map gating, and visible failures with integration tests.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Verification: all three acceptance criteria have evidence. The repeat load/unload ECS test creates one entity per authored object, removes them, and reloads with the same count. Invalid feature reference produces a visible error, Failed status, and a pending Lobby transition before readiness. Asset readiness uses Bevy 0.20.1 recursive dependency state; successful readiness is the only path that creates objects and requests Playing. Required Nix formatting, check, clippy, workspace tests (13 passed), context refresh, and diff check passed.

Follow-up verification: removed automatic startup transition to Loading so the Lobby remains available for TASK-15 join input. Loading begins only when the lobby explicitly requests it. Re-ran cargo fmt, check, clippy with -D warnings, workspace tests (13 passed), just context, and git diff --check; all passed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added the Loading-state lifecycle: validate authored data, wait for Tiled assets and recursive dependencies, create stable level-owned authored-object entities once, then enter Playing. Validation or asset failures are logged, exposed via LevelLifecycle, and return to Lobby. Completion unloads level-owned entities. The app remains in Lobby until an explicit transition requests Loading. Tests cover repeated load/unload counts, invalid-map failure routing, and visible diagnostics. All 13 workspace tests and required Nix checks passed.
<!-- SECTION:FINAL_SUMMARY:END -->
