---
id: TASK-4
title: M0-03 - Verify Nix baseline
status: Done
assignee:
  - '@codex'
created_date: '2026-12-11T22:09:30Z'
updated_date: '2026-12-11T22:34:48Z'
labels:
  - seed-M0-03
  - priority-P0
  - owner-agent
  - E-01
  - E-02
  - E-09
  - E-13
milestone: m-0
dependencies:
  - TASK-2
documentation:
  - requirements.md
  - README.md
modified_files:
  - backlog/tasks/task-4 - M0-03-Verify-Nix-baseline.md
priority: high
type: task
ordinal: 3000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M0-03
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M0-01
Requirement references: E-01, E-02, E-09, E-13

Implementation steps:
- Enter existing dev shell.
- check Rust, Cargo, backlog, just and platform prerequisites.
- run inherited checks before changing dependencies.

Requirement context:
- `E-01` (P0/C): Rust 1.100.1, Bevy 0.20.1 per existing template; 2D first, local assets. No silent version migration.
- `E-02` (P0/C): Nix flake defines development dependencies; preserve existing tooling and lockfiles. Tiled editor available through Nix if absent.
- `E-09` (P0/C): After Rust edits run `cargo fmt --all`, `cargo check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` in order. Quote exact failures.
- `E-13` (P0/C): Preserve existing `justfile`, OpenCode config, docs/ai references, optional Caveman/Ponytail/pixel-art skills, generated ignored AI context, optional host Llama scripts, assets shell and VS Code tasks.

Verification / expected evidence: Capture commands, exit codes and baseline build output.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Exact baseline failures recorded.
- [x] #2 no silent version changes.
- [x] #3 existing optional tools remain available as documented.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Verify the pinned Nix shell versions, required and optional tools, and prerequisite script without modifying configuration.
2. Run baseline formatting, check, clippy, and workspace tests in the documented order; capture exact exit results.
3. Record tool availability, any failures, and confirm dependency/toolchain files were not changed; verify each acceptance criterion.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Nix baseline verification (2026-12-11):
- `nix develop` reports rustc 1.100.1 (20ddd0171 2026-11-25) and cargo 1.100.1 (3acc79c0c 2026-11-05); `backlog --version` is 1.57.4; `just --version` is 1.59.0.
- `just --list` exposes run, watch, check, test, nextest, lint, release, context, AI commands, and tree.
- `bash ./scripts/check-requirements.sh --mode nix-shell`: exit 0, `requirements check: OK`; cargo, rustc, just, rg, fd, tree, cargo-watch, cargo-nextest and Xcode Command Line Tools detected. Generated project context is absent as expected.
- `nix develop .#assets` exposes convert (ImageMagick 7.1.2-36), pngquant 3.0.3, and ffmpeg 9.0.2 from Nix store paths.
- `cargo fmt --all -- --check`: exit 0. `cargo check --locked`: exit 0. `cargo clippy --workspace --all-targets --all-features -- -D warnings`: exit 0, no issues. `cargo test --workspace --locked`: exit 0, 0 tests in 1 suite.
- No baseline failures observed in these commands. Tiled is available at `/opt/homebrew/bin/tiled` through host PATH but is not declared in flake.nix; this is recorded for M0-05.
- `git status --short` shows only the three active/completed Backlog task records. Cargo manifests/lock, flake, source, and other project files are unchanged. No dependency or toolchain versions were changed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Verified the existing Nix baseline without changing project dependencies or toolchain versions. Prerequisite, formatting, locked check, Clippy, and workspace test commands passed; optional asset tools remain available. No baseline failures were found; the test suite currently contains zero tests. Tiled remains host-provided and not in the Nix flake.
<!-- SECTION:FINAL_SUMMARY:END -->
