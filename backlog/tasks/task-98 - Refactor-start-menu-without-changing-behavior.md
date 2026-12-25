---
id: TASK-98
title: Refactor start menu without changing behavior
status: Done
assignee:
  - '@codex'
created_date: '2026-12-17T07:08:18Z'
updated_date: '2026-12-17T07:17:52Z'
labels: []
dependencies: []
ordinal: 100000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Remove repeated mode mapping and separate UI construction in TASK-97.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Input precedence and button styling covered by regression tests
- [x] #2 No new workspace test failures
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Compare staged baseline, unify mode commands, extract UI sections and verify.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Staged baseline 213 passed, 5 failed. Refactor 216 passed, identical five level-001 failures including assertion values and locations. Unoptimized local Rust checks passed fmt, check and strict Clippy. Xvfb pixel comparisons matched at 720p, 1080p, 1024x768, 1920x810, Credits, shared keyboard ready and gameplay after Start. Controller tests simulated only.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Unified mode selection and separated menu construction and button styling. Three new regression tests passed with no observed behavior changes.
<!-- SECTION:FINAL_SUMMARY:END -->
