---
id: TASK-47
title: M2-18 - Implement development diagnostics
status: Done
assignee:
  - '@codex'
created_date: '2026-12-11T22:11:18Z'
updated_date: '2026-12-12T15:39:45Z'
labels:
  - seed-M2-18
  - priority-P0
  - owner-agent
  - E-12
milestone: m-2
dependencies:
  - TASK-46
  - TASK-37
documentation:
  - requirements.md
  - README.md
modified_files:
  - README.md
  - src/debug.rs
priority: high
type: task
ordinal: 46000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M2-18
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M2-09
Requirement references: E-12

Implementation steps:
- Expose mapping/ability test commands, collider overlay and reset via production APIs.
- document bindings.
- compile or gate out cheats in release.

Requirement context:
- `E-12` (P0/D): Development-only debug controls reuse production feature/reset APIs; no release cheats.

Verification / expected evidence: Debug and release smoke checks.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Debug actions use same transaction/reset path.
- [x] #2 release cannot invoke cheats.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add development-only F1/F2 commands that enqueue the registered mapping and ability features through the normal atomic feature transaction; keep R on the reset path from TASK-46.
2. Add an F3 collider outline using the existing collision geometry, player body extents, and authored goal bounds.
3. Document debug bindings and compile the handlers out of release builds.
4. Test feature-command outcomes and debug reset routing, then run required Nix checks plus the locked release build smoke check.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Added development-only F1/F2 feature requests: invert_controls and swap_abilities are enqueued with stable debug trigger IDs and use the registered production transaction. F3 toggles Bevy 0.20.1 Gizmos outlines derived from collision geometry, player body extents, and the authored goal. R remains on the TASK-46 Loading/reset path. README documents all debug bindings. All handlers and the overlay system are behind cfg(debug_assertions).

Verification: cargo fmt --all, cargo check, cargo clippy --workspace --all-targets --all-features -- -D warnings, cargo test --workspace (131 passed), cargo build --release --no-default-features --locked, just context, and git diff --check. Feature-command integration coverage confirms movement mapping and ability slots change through FeaturePlugin; reset routing is covered for Playing, Paused, and Complete. Collider overlay visual check was documented but not run.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Development diagnostics are implemented: F1 applies the registered movement feature, F2 applies the registered ability swap through the production atomic transaction, F3 shows collider outlines, and R uses the normal level reload path. These controls are excluded from release builds. The debug test suite passed and the locked release build completed. The visual overlay check remains for human review.
<!-- SECTION:FINAL_SUMMARY:END -->
