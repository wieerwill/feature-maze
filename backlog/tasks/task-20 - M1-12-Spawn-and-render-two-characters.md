---
id: TASK-20
title: M1-12 - Spawn and render two characters
status: Done
assignee:
  - '@codex'
created_date: '2026-12-11T22:10:09Z'
updated_date: '2026-12-12T09:09:05Z'
labels:
  - seed-M1-12
  - priority-P0
  - owner-agent
  - I-01
  - G-03
  - W-01
milestone: m-1
dependencies:
  - TASK-14
  - TASK-9
documentation:
  - requirements.md
  - README.md
modified_files:
  - src/world/lifecycle.rs
  - README.md
priority: high
type: task
ordinal: 19000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seed: M1-12
Priority: P0
Owner: Agent (human review/hardware where required)
Legacy parent: M1-05
Requirement references: I-01, G-03, W-01

Implementation steps:
- Spawn Witch/Druid from markers.
- use distinct primitive shapes/labels independent of spell color.
- attach body and level ownership.

Requirement context:
- `I-01` (P0/C): Exactly two local players: Witch and Druid. Character identity remains stable in the world. Controller-to-character binding never swaps.
- `G-03` (P0/C): Forest/grass setting; travel north through trees and bushes. Primitive, angular, low-color visuals are acceptable for MVP.
- `W-01` (P0/C): Equal movement speed; players collide with each other and solid obstacles.

Verification / expected evidence: Fixture screenshot and entity assertions.

Boundary: Implement only the steps above. Referenced requirements may be completed across multiple tasks; do not claim full verification until all applicable evidence is collected.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Exactly two characters.
- [x] #2 stable IDs.
- [x] #3 spawn positions match authored markers.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Materialize validated Spawn markers as exactly two stable Witch/Druid player entities with immutable identities, body extents, level ownership, and distinct primitive visuals.
2. Keep non-player authored objects in their existing definition-backed entities and render players at the converted marker positions.
3. Add entity, stable-ID, body, identity, and position assertions from the disposable schema fixture, then run required Nix checks.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Acceptance evidence: #1 fixture lifecycle assertion found exactly two PlayerIdentity entities. #2 Witch is PlayerId::One and Druid is PlayerId::Two; both carry level-scoped PlayerSpawnId values. #3 transforms equal fixture marker positions (-464, 272) and (496, -272). The same test checks body extents, distinct sprite sizes/colors, and non-player authored-object counts. Verification passed: cargo fmt --all; cargo check --locked; cargo clippy --workspace --all-targets --all-features -- -D warnings; cargo test --workspace --locked (28 passed); just context; git diff --check. Screenshot limitation: cargo run launched, but no capturable display was available (screencapture reported "could not create image from display"); UI keyboard automation also failed with macOS error -10827. Automated entity and render-component assertions passed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Implemented fixture-driven Witch and Druid spawning with stable level-scoped spawn IDs, fixed player identities, body extents, and distinct primitive sprites. Added entity assertions and README manual steps. All required Nix checks passed (28 tests). Screenshot could not be captured because the execution environment exposes no display; this limitation is recorded, and the acceptance criteria are verified by automated assertions.
<!-- SECTION:FINAL_SUMMARY:END -->
