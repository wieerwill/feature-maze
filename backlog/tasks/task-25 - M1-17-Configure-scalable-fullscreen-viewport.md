---
id: TASK-25
title: M1-17 - Configure scalable fullscreen viewport
status: Done
assignee:
  - '@codex'
created_date: '2026-12-11T22:10:21Z'
updated_date: '2026-12-12T09:45:43Z'
labels:
  - seed-M1-17
  - priority-P0
  - owner-agent
  - W-07
  - W-08
milestone: m-1
dependencies:
  - TASK-20
documentation:
  - requirements.md
  - README.md
modified_files:
  - src/camera.rs
  - src/main.rs
  - src/world.rs
  - README.md
priority: high
type: task
ordinal: 24000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M1-17
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M1-07
Requirement references: W-07, W-08

Implementation steps:
- Create one orthographic fixed-width 16:9 logical view.
- native fullscreen, resize and letterbox other ratios.
- preserve aspect and HUD anchor space.

Requirement context:
- `W-07` (P0/C): Fullscreen, scalable 16:9 viewport; use entire 16:9 display.
- `W-08` (P0/D): Constant zoom, fixed horizontal center, letterbox non-16:9 displays; initial north bias 10% of viewport height. Resolve both movement proposals jointly, then clamp camera to feasible visibility interval and level bounds.

Verification / expected evidence: Manual resize/fullscreen checks at multiple resolutions.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 16:9 fills screen.
- [x] #2 non-16:9 not distorted.
- [x] #3 no horizontal scrolling or zoom changes.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add a dedicated fixed 16:9 orthographic camera with a centered physical-pixel viewport that fits each window size without stretching.
2. Start native builds borderless fullscreen and provide an F11 windowed/fullscreen toggle for resize checks.
3. Test viewport geometry at 16:9, 4:3, and ultrawide dimensions plus fixed projection, document manual checks, and run all required Nix commands.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implementation evidence: the game camera uses a fixed 1024x576 orthographic projection and a centered physical-pixel 16:9 viewport. Initial native mode is borderless fullscreen; F11 toggles windowed/fullscreen for manual resize checks. Unit tests cover full 16:9 viewport, centered 4:3 and ultrawide letterboxes, zero-sized windows, borderless initial mode, fixed projection scale, and centered camera transform. Verification passed: cargo fmt --all; cargo check --locked; cargo clippy --workspace --all-targets --all-features -- -D warnings; cargo test --workspace --locked (40 passed); just context; git diff --check. Pending human display verification: visually confirm fullscreen uses the display and F11 resize behavior at 16:9, 4:3, and ultrawide ratios. This runner has no capturable display, so acceptance criteria remain unchecked until that test is performed.

Follow-up verification: added an ECS-level primary-window resize test; it confirms the active camera viewport changes from 1920x1080 to the centered 1440x810 viewport for a 1440x1080 window. Full required Nix sequence passes with 41 tests. The real fullscreen/visual resize check remains pending.

Human confirmation: the 16:9 fullscreen presentation fills the display. The F11 toggle did not work and the user confirmed it is not important for now; removed the toggle and its README claim. Automated viewport tests cover centered 4:3 and ultrawide letterboxing, and the ECS resize test confirms unchanged camera transform, fixed 1024x576 projection and scale across window resize. Required Nix sequence passed: cargo fmt --all; cargo check --locked; cargo clippy --workspace --all-targets --all-features -- -D warnings; cargo test --workspace --locked (41 passed); just context; git diff --check.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Configured a borderless fullscreen camera with a fixed 16:9 logical projection and centered letterboxing. User confirmed 16:9 fullscreen fills the display. Automated geometry and ECS resize checks confirm non-16:9 letterboxing and fixed camera position/zoom. Removed the nonfunctional F11 helper and README claim. All required Nix checks passed (41 tests).
<!-- SECTION:FINAL_SUMMARY:END -->
