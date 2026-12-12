---
id: TASK-35
title: M2-06 - Implement bounded wrong-color reflection
status: Done
assignee:
  - '@codex'
created_date: '2026-12-11T22:10:48Z'
updated_date: '2026-12-12T13:39:27Z'
labels:
  - seed-M2-06
  - priority-P0
  - owner-agent
  - A-06
  - A-07
milestone: m-2
dependencies:
  - TASK-34
documentation:
  - requirements.md
  - README.md
decisions:
  - decision-1
modified_files:
  - src/abilities.rs
  - README.md
priority: high
type: task
ordinal: 34000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M2-06
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M2-02
Requirement references: A-06, A-07

Implementation steps:
- Record Q28 ambiguity.
- provisionally use explicit bounce wording, one reflection then despawn on next solid hit.
- offset from contact to avoid repeated overlap.
- no refund.

Requirement context:
- `A-06` (P0/O): Q28 contains conflicting choice A (disappear) and explicit wording 'bounce'. Prior design provisionally prioritizes bounce; confirm before final balancing.
- `A-07` (P0/D): One wrong-color reflection, then despawn on next solid hit; bounded lifetime/range (initial range proposal 12 tiles), ordinary walls stop shots, no refund.

Verification / expected evidence: Reflection angle/contact tests and decision record.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Wrong-color shot reflects once.
- [x] #2 lifetime remains bounded.
- [x] #3 no repeated collision loop.
- [x] #4 unresolved approval visible.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add a one-reflection flag to projectiles and keep it separate from owner ability resources.
2. On the first wrong-color barrier hit, reflect direction using the swept contact normal, offset outside the barrier, and debit the offset from remaining range. Keep lifetime bounded and preserve no-refund behavior.
3. Consume the projectile on the next solid, barrier, or world-bound hit; matching-color barriers still open normally.
4. Record Q28 as a proposed, unresolved decision and link it to this task.
5. Test reflection direction/contact offset, no repeated overlap, second-solid despawn, bounded lifetime/range, and matching-color behavior; run required checks and finalize.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Returned to the ready queue before implementation so TASK-34 could close a discovered spawn-validation gap; no reflection changes were started.

Created decision-1 in Proposed status for Q28. It records the one-reflection behavior as provisional and explicitly leaves human approval unresolved.

Implemented a one-reflection flag. The first wrong-color barrier hit reflects direction across the swept contact normal, offsets the projectile 1.0 world unit outside the collider, debits the offset from range, and advances lifetime by virtual frame time. Subsequent wall, barrier, or bounds hits consume it; a matching barrier still opens, and mana is not refunded. Q28 is linked to decision-1 in Proposed status; it remains unapproved. Tests cover oblique reflection angle, contact offset, no repeated overlap, bounded range/lifetime, no refund, and next-wall despawn. cargo fmt --all, cargo check, cargo clippy --workspace --all-targets --all-features -- -D warnings, cargo test --workspace (83 passed), just context, and git diff --check passed. README contains the manual fixture procedure; interactive play was not run.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Implemented one provisional wrong-color reflection with contact offset, bounded lifetime/range, and despawn on the next solid hit. No mana is refunded. Q28 remains visibly unapproved in proposed decision-1. All 83 workspace tests and required Nix checks passed.
<!-- SECTION:FINAL_SUMMARY:END -->
