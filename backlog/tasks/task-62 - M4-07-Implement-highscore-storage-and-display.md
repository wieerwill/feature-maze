---
id: TASK-62
title: M4-07 - Implement highscore storage and display
status: Done
assignee:
  - '@codex'
created_date: '2026-12-11T22:11:54Z'
updated_date: '2026-12-19T21:46:17Z'
labels:
  - seed-M4-07
  - priority-P1
  - owner-agent
  - U-07
  - U-08
milestone: m-4
dependencies:
  - TASK-61
documentation:
  - requirements.md
  - README.md
modified_files:
  - Cargo.toml
  - Cargo.lock
  - README.md
  - requirements.md
  - src/main.rs
  - src/goal.rs
  - src/level_timer.rs
  - src/leaderboard.rs
  - src/input/mod.rs
  - src/input/menu.rs
  - src/input/pause.rs
  - src/input/test_support.rs
  - src/input/victory.rs
  - src/ui.rs
  - src/ui/start_menu.rs
  - src/ui/widgets.rs
  - src/ui/victory.rs
  - src/world/lifecycle.rs
priority: medium
type: task
ordinal: 61000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M4-07
Priority: P1
Owner: Agent (human review/hardware where required)
Legacy parent: M4-04
Requirement references: U-07, U-08

Implementation steps:
- Implement approved ranking and persistence only.
- display top three and own rank outside top three.
- handle missing/corrupt data safely.

Requirement context:
- `U-07` (P1/C): Highscore shows top three and own rank if outside top three.
- `U-08` (P1/O): Score metric, ties, persistence and victory/death ranking not decided.

Verification / expected evidence: Ranking unit tests and restart persistence check.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Ranking matches approved examples.
- [x] #2 ties and persistence tested.
- [x] #3 no crash on invalid data.
- [x] #4 Replace the final overlay with a responsive widget menu, editable 20-character team name, replay, lobby and native quit over the frozen final map.
- [x] #5 Players can name their team and save the very first ranked result without placeholder rows.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Keep the completed scene until exit. Track full-run eligibility and persist validated scores. Add victory input and responsive UI using shared widgets. Test ranking, storage, state changes and menu interaction, then document verification.

For an empty board, show only the first team’s live rank preview, focus the name field, and explain how to save. Omit unfilled ranks and test unranked empty boards too.

Review follow-up: guard score writes against stale data, clarify victory input and shared UI code, and verify ranking, input, and persistence with the existing checks and a stale-writer regression.

Review the staged victory flow. Keep one editable score name, separate UI text from save state, simplify readiness and input handling, and check idle updates, storage contention and ranking without changing the score format.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The user approved implementing victory scoring now. Existing Complete flow supports it independently of TASK-60 death flow, so removed that prerequisite.

Passed cargo fmt --all, cargo check, cargo clippy --workspace --all-targets --all-features -- -D warnings, cargo test --workspace (244 passed), cargo check --target wasm32-unknown-unknown --no-default-features, just context and cargo build. Tests cover eligibility, ties, repeat names, corrupt data protection, simulated gamepad navigation and menu state. Native headless smoke used disposable copies of levels with spawns at goals. Verified initial team entry by pointer and keyboard, single save of Art duo, persistence after process restart, later-start empty leaderboard, native quit, replay and lobby. Inspected 16:9, 4:3 and ultrawide. Physical controllers, complete authored playthrough and browser runtime unverified.

Review verified cargo fmt --all, cargo check, cargo clippy --workspace --all-targets --all-features -- -D warnings, cargo test --workspace (247 passed), cargo check --target wasm32-unknown-unknown --no-default-features, just context and cargo build. Regression checks cover idle input, name preview and saving, equivalent Level 1 paths, and busy and stale writers. Native headless smoke on disposable levels verified keyboard entry, a single fourth-place save, fresh fifth-place replay and return to lobby. Inspected 1280x720, 1024x768 and 1920x810. No browser runtime, physical controllers or full authored playthrough in this review.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Replaced the temporary overlay with a responsive victory screen using existing widgets over the final scene. Added local ranked results with first-run name entry and top three plus personal rank. No authored maps changed.

The name preview and save now use one score entry. The UI renders typed score states, idle frames leave the editor unchanged, and desktop saves report a busy lock immediately. Lobby starts and replays share the Level 1 eligibility check. The score format is unchanged.
<!-- SECTION:FINAL_SUMMARY:END -->
