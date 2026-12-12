---
id: TASK-48.1
title: Add a trap to the default example level
status: Done
assignee:
  - '@codex'
created_date: '2026-12-12T16:44:45Z'
updated_date: '2026-12-12T17:48:06Z'
labels: []
milestone: m-2
dependencies: []
references:
  - assets/fixtures/level-scroll.tmx
documentation:
  - README.md
modified_files:
  - assets/fixtures/level-scroll.tmx
  - src/world/lifecycle.rs
  - README.md
parent_task_id: TASK-48
priority: medium
type: task
ordinal: 88000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The default cargo run map is the disposable level-scroll fixture, but it has no trap. Add one reachable example trigger so developers can test the already implemented one-shot movement inversion and slow-motion behavior without swapping map configuration. Keep human-authored production levels unchanged.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The default level contains exactly one grid-aligned invert_controls trap that is reachable from the south spawns without overlapping existing solids or gameplay objects.
- [x] #2 Automated coverage validates the default map and confirms its authored trap is spawned and can activate once.
- [x] #3 The README cargo run walkthrough explains how to trigger and observe the example trap, then reset it.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Place one grid-aligned invert_controls trap on the reachable route north of the existing south spawns, without overlapping map objects or solids.
2. Add regression coverage for default map validation, trap spawning, crossing, and one-shot behavior.
3. Update the default cargo run walkthrough and run the required Nix verification sequence.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Added trap object 11 to default level-scroll.tmx at grid-aligned coordinates immediately north of both south spawns, using the registered invert_controls feature. Regression coverage verifies exactly one trap, grid alignment, no overlap with existing geometry or start positions, clear paths from both spawns, runtime spawn, successful crossing, and one-shot consumption. README documents cargo run, the control inversion, slow-motion window, expanding ring, and R reset. Verification passed: cargo fmt --all, cargo check, cargo clippy --workspace --all-targets --all-features -- -D warnings, cargo test --workspace (133 passed), just context, and git diff --check. No production levels were changed.

All three acceptance criteria have passing evidence and are checked. Task-specific commit remains pending: the pre-existing M1/M2 implementation is staged across 42 paths, including README.md and src/world/lifecycle.rs, so committing the selected changed files would include unrelated task work. The staged index was left untouched.

Human review: the user explicitly accepted this subtask as done and reviewed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added a reachable invert_controls trap to the default level-scroll fixture and documented the cargo run walkthrough. Automated coverage verifies grid alignment, reachability, spawning, and one-shot activation. Formatting, check, clippy, workspace tests (133 passed), just context, and diff checks passed. User reviewed and accepted.
<!-- SECTION:FINAL_SUMMARY:END -->
