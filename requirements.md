# GameJam 26 — Requirements and Decision Baseline

**Theme:** It's a feature, not a bug  
**Baseline:** 2026-12-11  
**Status:** Specification, not implementation evidence.

## 1. Purpose and governance

This document records what the game must do, why, and how to verify it. It complements `README.md` (game and setup), `AGENTS.md` (agent workflow), and `backlog.md` (implementation plan). The live Backlog.md CLI records remain authoritative for task status. Stable requirement IDs below should be referenced in task acceptance criteria and test evidence. Do not mark requirements verified merely because code exists. Record build/commit, test method, result, and any limitation. Changes to confirmed behavior require human approval; update affected documentation and tasks together. Never silently reinterpret conflicting answers.

**Legend:** P0 = MVP; P1 = intended post-MVP; P2 = optional extension. C = confirmed by team or existing template; D = proposed implementation default from prior design, not explicit approval; O = unresolved. Every checkbox starts unchecked. Verification descriptions are acceptance tests, not completed tests. Milestone references use the bootstrap IDs in `backlog.md`, not actual CLI-generated IDs.

## 2. Product goals and scope

| ID | Scope/status | Requirement and rationale | Verification |
|---|---|---|---|
| G-01 | P0/C | Build a local two-player cooperative top-down game in a 48-hour jam. A broken-looking input/ability mapping is a useful feature, not merely a punishment. | Two humans demonstrate the feature and finish a level. |
| G-02 | P0/C | Evoke surprise, confusion, relief and comedy. Cooperation and communication should turn disruption into progress. | Observe first-time playtest; ask whether confusion became understandable and enjoyable. |
| G-03 | P0/C | Forest/grass setting; travel north through trees and bushes. Primitive, angular, low-color visuals are acceptable for MVP. | Inspect first playable map. |
| G-04 | P0/C | MVP contains one complete manually authored level, two players, movement, collision, camera, abilities, mana, feature triggers, checkpoint activation, HUD and goal. | Complete without debug commands. |
| G-05 | P0/C | No enemies, countdown, final graphics or full death/restore required for MVP. Do not let optional work delay core testing. | Review scope at M3. |
| G-06 | P0/C | Target 30–120 seconds per level, depending on difficulty and progress; not a time limit. | Time representative human runs and record results. |
| G-07 | P1/C | Progress through multiple levels; both players cooperate throughout. | Complete consecutive levels. |
| G-08 | P0/C | All code, identifiers, comments, documentation, tasks and user-facing text in English. | Review repository and UI. |

## 3. Character identity and local input

| ID | Scope/status | Requirement and rationale | Verification |
|---|---|---|---|
| I-01 | P0/C | Exactly two local players: Witch and Druid. Character identity remains stable in the world. Controller-to-character binding never swaps. | Trigger every feature; identity and binding unchanged. |
| I-02 | P0/C | Join by button press; first controller Witch, second Druid. Support Xbox and other controllers through generic gamepad input. | Join in both physical connection orders; test actual hardware. |
| I-03 | P0/C | Supported configurations only: two gamepads, one gamepad plus keyboard, or two players on one keyboard. No network multiplayer. | Complete a run in each mode. |
| I-04 | P0/C | Movement via left analog stick or D-pad, whichever is available; keyboard WASD and arrow keys. Diagonal movement allowed. | Test cardinal and diagonal input on each device. |
| I-05 | P0/C | Cast is the only action button; there is no interact action, because checkpoints and door buttons trigger on entering range. Players only execute their own character's actions. | Verify no action is routed to partner and G/L/East do nothing. |
| I-06 | P0/C | Disconnect pauses the entire game and displays a pause overlay. | Unplug during movement and casting. |
| I-07 | P0/D | Explicit lobby mode selection; mixed mode gamepad Witch, keyboard Druid. Keyboard F and K for cast; gamepad South (Xbox A). | Verify bindings and HUD in all modes. |
| I-08 | P0/D | Deadzone, normalized diagonals, no doubled stick/D-pad input; explicit rejoin to same slot and neutral input before resuming. Never silently reassign devices. | Hold inputs, reconnect, compare diagonal/cardinal speeds. |
| I-09 | P0/C | Movement and actions held during a feature change must be released before reinterpretation; analog controls must return to neutral. | Hold stick/key/button through swap; no movement or cast under new mapping until fresh input. |
| I-10 | P0/D | Conservatively gate all gameplay controls on both devices at exchange; clear stale intents and require fresh action edges. | Hold unaffected and affected controls during combined exchange. |

## 4. Movement, world and camera

| ID | Scope/status | Requirement and rationale | Verification |
|---|---|---|---|
| W-01 | P0/C | Equal movement speed; players collide with each other and solid obstacles. | Compare speed, attempt head-on crossing and wall penetration. |
| W-02 | P0/C | Witch can traverse chasm areas that Druid cannot; Druid can traverse tunnel areas that Witch cannot. These are intrinsic identity permissions, not swapped spell slots. | Test both characters against both terrain types before and after exchange. |
| W-03 | P0/C | Fixed world width, variable level height; left/right boundaries cannot be crossed. Backtracking south is always possible. | Walk against all bounds and return through earlier areas. |
| W-04 | P0/C | Shared camera scrolls vertically in both directions; both characters remain visible with margin. No horizontal scrolling or split-screen. | Move together and apart at level edges. |
| W-05 | P0/C | Camera follows midpoint with northward bias: when side by side, players appear slightly below screen center to reveal upcoming terrain. | Compare visible space north/south away from level bounds. |
| W-06 | P0/C | At maximum vertical separation, block movement farther apart but allow movement toward each other. Do not drag or teleport either player. | Both move outward simultaneously, then reunite. |
| W-07 | P0/C | Fullscreen, scalable 16:9 viewport; use entire 16:9 display. | Test fullscreen and resize. |
| W-08 | P0/D | Constant zoom, fixed horizontal center, letterbox non-16:9 displays; initial north bias 10% of viewport height. Resolve both movement proposals jointly, then clamp camera to feasible visibility interval and level bounds. | Resize and test simultaneous opposing motion; no order-dependent offscreen movement. |
| W-09 | P0/D | Frame-rate-independent movement, simple collision geometry, no tunneling or corner penetration; avoid player collision deadlocks. | Test low frame rates, diagonal corners and narrow passages. |

Camera reference: for viewport height H, player center y, half-height r and margin m, feasible camera center is `[y+r+m-H/2, y-r-m+H/2]`. Intersect both intervals and world bounds. Target is `(y_witch+y_druid)/2 + look_ahead`. Reserve map padding or explicitly document margin relaxation at boundaries; never hide a player. Exact margin and speed remain configurable.

## 5. Abilities and mana

| ID | Scope/status | Requirement and rationale | Verification |
|---|---|---|---|
| A-01 | P0/C | Witch starts with red fireball, Druid blue, unless level preset overrides. One active ability per character initially; architecture extensible to four. | Inspect initial state and alternate preset. |
| A-02 | P0/C | Red fireball destroys red barriers; blue destroys blue barriers. Each projectile destroys at most one obstacle and is consumed. | Shoot matching and mismatching barriers. |
| A-03 | P0/C | Shoot in last movement direction. Projectiles do not hit the other player. | Move in each direction, stop and cast; shoot through partner. |
| A-04 | P0/C | Separate mana pools, maximum 100%; each successful shot costs 10 percentage points, regeneration 3 points per second; cannot cast below 10. | From 100, cast once to 90; verify independent regeneration, cap and rejection below 10. |
| A-05 | P0/C | Cast cooldown 0.5 seconds, adjustable later. | Attempt casts immediately before and after cooldown. |
| A-06 | P0/O | Q28 contains conflicting choice A (disappear) and explicit wording 'bounce'. Prior design provisionally prioritizes bounce; confirm before final balancing. | Wrong-color hit follows approved behavior. |
| A-07 | P0/D | One wrong-color reflection, then despawn on next solid hit; bounded lifetime/range (initial range proposal 12 tiles), ordinary walls stop shots, no refund. | Test reflection, lifetime, walls and repeated collisions. |
| A-08 | P0/D | Mana starts full, regeneration and cooldown use gameplay time; pause freezes them, slow motion scales them. Swap does not reset or exchange mana/cooldown. No auto-fire; interaction costs no mana. | Swap while depleted and cooling down; pause and slow motion. |
| A-09 | P0/D | Facing defaults north; update from last nonzero mapped movement intent. | Cast before movement and after remapped movement. |

## 6. Feature system

| ID | Scope/status | Requirement and rationale | Verification |
|---|---|---|---|
| F-01 | P0/C | Features are predefined by level design, not random. Reproducibility enables puzzle design and testing. | Reset and repeat same trigger; identical result. |
| F-02 | P0/C | Every feature affects both players; mappings may differ per player. Ability exchange changes character-owned abilities, not identities or controller routing. | Observe both states in same update. |
| F-03 | P0/C | Multiple independent categories can coexist: movement mapping, action-button mapping, ability assignment. | Apply combined feature; all categories work. |
| F-04 | P0/C | Movement mappings are absolute relative to standard controls, not accumulated. Standard controls can be restored. | Apply same rotation twice; result remains same rotation; reset identity. |
| F-05 | P0/C | Effects persist until replaced in same category or level end. Next level starts with explicit preset for controls and abilities. | Apply movement-only change; ability state persists; transition resets to preset. |
| F-06 | P0/C | Visible traps activate once when either player enters. Simultaneous entry must not activate twice. | Cross with either/both; leave and re-enter. |
| F-07 | P0/C | Checkpoints activate once when a player enters their interaction range; activation is irreversible during forward play. | Walk into range, stay, leave and re-enter, attempt reactivation. |
| F-08 | P0/C | Feature activation visibly emits expanding light ring from trigger to screen edges; both players see it. | Trigger at different world positions and camera offsets. |
| F-09 | P0/C | Slow-motion movement during exchange, not a full stop. | Move during exchange and verify normal speed returns. |
| F-10 | P0/D | Initial transformations: identity, invert X/Y, rotations 90/180/270; current ability-slot exchange. | Unit-test cardinal/diagonal vectors and slot swaps. |
| F-11 | P0/D | Atomic both-player transaction; stable trigger-ID order for simultaneous distinct features; deduplicate same trigger. | Trigger two different effects in same update and replay. |
| F-12 | P0/D | Initial slow-motion duration 0.6 real seconds, scale 0.35; pause takes precedence. | Test pause and overlapping effects; no permanent slow motion. |
| F-13 | P0/C | At least one feature must be necessary to progress, not simply cosmetic or avoidable. | Attempt completion without mandatory exchange; must fail, then succeed with exchange. |

## 7. Level authoring and puzzle contract

| ID | Scope/status | Requirement and rationale | Verification |
|---|---|---|---|
| L-01 | P0/C | Humans manually author production maps in Tiled, raster-based obstacles. Agent implements loading and integration, not production level design. | Review committed map ownership and loader. |
| L-02 | P0/C | Split routes must place each character on its appropriate side using identity-exclusive terrain; allow return south to switch sides when needed. | Attempt wrong-side entry and backtracking. |
| L-03 | P0/C | Design split puzzles so both characters can occupy separate routes and swap abilities when necessary. No irreversible wrong-side softlock. | Test both arrival orders, early/late swap and retreat. |
| L-04 | P0/D | First level: safe introduction, colored barriers, exclusive split with reversed-color barriers and reachable checkpoint, movement trap, reunion and goal. | Complete human-authored map and inspect intended progression. |
| L-05 | P0/D | Prevent cross-corridor projectile bypass, ensure checkpoint reachable before blocked gates, routes compatible with camera separation, enough space for both colliding bodies. | Try bypasses and maximum separation; test both arrival orders. |
| L-06 | P0/C | Goal completes only while both players simultaneously occupy goal field/gate. Either may leave before completion. | Enter one at a time, leave, then enter together. |
| L-07 | P0/D | Finite orthogonal TMX, local TSX/PNG, fixed width, variable height, grid-aligned rectangles, relative asset paths. | Load disposable fixture and human map. |
| L-08 | P0/D | Validate schema, stable IDs, bounds, spawn count, feature references, trigger area and goal capacity; errors identify map and object. | Load malformed fixtures and inspect diagnostics. |
| L-09 | P0/D | One coordinate conversion boundary from Tiled Y-down to Bevy Y-up; no double conversion. | Compare known fixture object positions and map edges. |
| L-10 | P0/D | Agent may create tiny disposable integration fixtures and schema documentation. With explicit user authorization, the agent may make minimal gameplay-object edits to existing production maps; it must not generate or replace a production map. | Inspect diffs. |
| L-11 | P0/C | Authors place red or blue 32x32 `Door` rectangles and linked 32x32 `Button` rectangles on the `Gameplay` layer. Doors start closed, block players and projectiles, and become invisible and passable while open. Either player entering range of a button toggles its door once per entry; all buttons linked to that door show its current state. `Button.door_id` references a stable `Door` object ID in the same map. | Validate the door and button properties and references; test both players, open and close, both colors, multiple buttons, closed collision, and open passage in the disposable fixture. |

### Tiled authoring schema v1 (verified with the pinned plugin)

Production levels are finite orthogonal TMX maps, 32 tiles wide with variable height. Tiles are 32x32 Tiled pixels (32 Bevy world units under current `GameTuning` defaults). Use local TSX/PNG files and grid-aligned, unrotated gameplay rectangles. Layer names and object classes, including property values and shapes, are specified in the [Tiled authoring contract in README.md](README.md#tiled-authoring-contract-v1).

Maps live at `assets/levels/<level_name>.tmx` and have map properties `level_id` (positive stable integer) and `initial_preset_id` (nonempty string), plus an optional `time_limit_seconds` (positive integer) per-attempt countdown whose expiry reloads the level. TSX files and images live under `assets/tilesets/` and use relative paths. `initial_preset_id` references the level-preset registry. Trap and checkpoint `feature_id` properties reference the typed feature registry. A `Gameplay` Goal may specify a string `destination` relative to its containing TMX file; both players must occupy the same goal to load that destination, while a goal without one completes the run. Multiple goals may route to different TMX files. Numeric Tiled object IDs are unique within a map, are not manually changed or reused, and are scoped by `level_id` at runtime. The pinned `bevy_ecs_tiled` converts Tiled's top-left, Y-down map/object positions to Bevy world coordinates once; game systems do not flip Y again.

No arbitrary scripts in map properties. Destroyed barriers disappear visually and cease blocking. Structural validation does not prove puzzle solvability; human playtesting is mandatory. The disposable fixture is for editor and loader setup only and is not a production map.

## 8. Checkpoints, death and progression

| ID | Scope/status | Requirement and rationale | Verification |
|---|---|---|---|
| S-01 | P0/C | Multiple checkpoints per level supported, placed in Tiled. Start position is an implicit checkpoint with three revives. | Load map with multiple checkpoints and inspect initial state. |
| S-02 | P0/D | Start checkpoint does not trigger exchange on initial spawn. Newly activated checkpoint becomes current after applying feature. | Start and activate two checkpoints. |
| S-03 | P1/C | Death of either player restores both at current checkpoint. Restore mappings and abilities from after activation, plus destroyed barriers and trap states from checkpoint. | Change state after checkpoint, kill either player, compare restored state. |
| S-04 | P1/C | Three revivals per checkpoint; each use visibly shrinks/degrades it. When no checkpoint remains available, next death ends run. | Three successful restores; fourth death game over. |
| S-05 | P1/C | Restore does not trigger feature again. | Compare mapping and ability state before/after restore. |
| S-06 | P1/D | No fallback to older checkpoints; charges outside rollback snapshot. Restore mana/cooldown and safe paired spawn positions; clear transient projectiles. | Exhaust latest checkpoint; test snapshot and charge monotonicity. |
| S-07 | P1/C | A simultaneous goal visit loads the goal's authored `destination` map, which applies that map's predefined ability and input preset; a goal without a destination completes the run. Show a short level-number overlay. | Complete two maps with distinct destinations and presets. |
| S-08 | P0/D | Debug reset reloads level preset, positions, barriers, triggers, mana and camera while retaining device bindings. | Reset repeatedly; no duplicate entities or stale intents. |

Checkpoint activation is MVP; death, snapshot restore and degradation are post-MVP. Irreversible activation applies to forward play; snapshot restore explicitly restores trigger states as of the checkpoint. Exact handling of older checkpoint objects after restore must be tested.

## 9. UI and game flow

| ID | Scope/status | Requirement and rationale | Verification |
|---|---|---|---|
| U-01 | P0/C | Bottom-left and bottom-right player HUDs show current abilities with colors, and full control mappings with arrows/colors. Support up to four ability indicators later. | Compare HUD to actual actions after every feature. |
| U-02 | P0/D | Show stable character label, mana, action bindings; use labels as well as color for readability. | Inspect at multiple resolutions and after swap. |
| U-03 | P0/C | Pause overlay on controller loss. | Disconnect and reconnect. |
| U-04 | P0/D | At the final goal, show the [victory menu](README.md#victory-and-local-leaderboard) over the frozen level. Keep debug reset available in development. | Replay from Level 1 with the same players, return to the lobby and test Quit on desktop. |
| U-05 | P1/C | Title screen: Space starts, Escape quits, credits. | Exercise all actions. |
| U-06 | P1/C | Death screen with English equivalent of 'Ihr seid Tod' (proposed 'You are dead'), restart gameplay and quit. | Exhaust revives; restart and quit. |
| U-07 | P1/C | Show the three fastest times, omitting empty ranks. Highlight the current ranked result and show it separately if it falls below third place. | Check the first entry on an empty board, a top-three finish and a fourth-place finish. |
| U-08 | P1/C | Only runs that start at Level 1 and reach victory qualify. Teams can save each result locally once under a name of up to 20 characters. Rank by ascending whole-second TOTAL including retries. Earlier submissions win ties. | [Verify persistence](README.md#leaderboard-storage-and-verification), repeat names, ties, unsaved exits and unranked later starts. |
| U-09 | P0/D | Escape during gameplay opens pause; Space starts when both slots ready. | Verify no accidental quit during gameplay. |

## 10. Engineering and agent requirements

| ID | Scope/status | Requirement and rationale | Verification |
|---|---|---|---|
| E-01 | P0/C | Rust 1.100.1, Bevy 0.20.1 per existing template; 2D first, local assets. No silent version migration. | Inspect manifests and actual tool versions; build. |
| E-02 | P0/C | Nix flake defines development dependencies; preserve existing tooling and lockfiles. Tiled editor available through Nix if absent. | Fresh `nix develop`, build without undeclared prerequisites except documented host requirements. |
| E-03 | P0/C | Use upstream `bevy_ecs_tiled/examples/demo_topdown` as starter. Adapt loading and properties; replace single-player mouse navigation and camera. | Inspect pinned upstream revision, integration and attribution. |
| E-04 | P0/D | Pin compatible dependency release/revision, verify one Bevy version in dependency tree; prior candidate range bevy_ecs_tiled 0.14–0.16 is not a build result. | Cargo metadata/tree and actual compile. |
| E-05 | P0/C | Thin main, focused ECS plugins/systems; components for entity data, resources for shared state, explicit game states and event/message boundaries appropriate to pinned Bevy API. Prefer built-ins. | Architecture review; no giant systems or invented APIs. |
| E-06 | P0/D | Separate input, player, abilities, features, world, checkpoint, camera, UI, state and debug. Raw device input becomes semantic intent before gameplay. | Verify gameplay systems do not read physical buttons directly. |
| E-07 | P0/C | Agent follows AGENTS.md and README.md, small tasks/diffs, preserves AI context and optional tooling. | Review changes and workflow. |
| E-08 | P0/C | Use Backlog.md CLI for all tracked records; run `backlog agent-instructions` before tracked work; no direct edits under backlog/. | Inspect task history and acceptance criteria. |
| E-09 | P0/C | After Rust edits run `cargo fmt --all`, `cargo check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` in order. Quote exact failures. | Record actual outputs. |
| E-10 | P0/D | Add unit/regression tests, run `cargo test`, locked release build `cargo build --release --no-default-features --locked`, refresh `just context`. | Record results; do not claim unrun checks pass. |
| E-11 | P0/D | Native desktop remains a supported development target. Browser input, fullscreen gesture, audio and asset loading require real browser checks before support is claimed. | Actual target-machine/browser smoke test. |
| E-12 | P0/D | Development-only debug controls reuse production feature/reset APIs; no release cheats. | Test debug build and release behavior. |
| E-13 | P0/C | Preserve existing `justfile`, OpenCode config, docs/ai references, optional Caveman/Ponytail/pixel-art skills, generated ignored AI context, optional host Llama scripts, assets shell and VS Code tasks. | Compare template files; run context generator. |
| E-14 | P0/D | WASM browser distribution as a self-contained HTML5 ZIP for itch.io is mandatory for release. Keep native desktop builds available. | Run `just release`; validate the archive and play the packaged build in supported browsers. |

## 11. Verification gates and traceability

| Gate / bootstrap tasks | Requirement groups | Required evidence |
|---|---|---|
| M0 — reproducible starter | E-01–E-04, E-07–E-09, E-13 | Nix/tool versions, pinned dependency, fixture loading, task import. |
| M1 — movement | I-01–I-08, W-01–W-09, L-01, L-07–L-10 | Two-player fixture, collision, camera, device modes, disconnect; schema handed to designers. |
| M2 — feature loop | I-09–I-10, A-01–A-09, F-01–F-12, L-06, S-01–S-02, S-08, U-01–U-04, E-05–E-06, E-12 | Unit tests and fixture run with swap, traps, mana, barriers, checkpoint, goal and reset. |
| M3 — MVP | G-01–G-06, G-08, F-13, L-02–L-05, all applicable P0, E-10–E-11 | Human-authored level completed by two humans without debug; no known softlocks; hardware and build evidence; human sign-off. |
| M4 — post-MVP | G-07, S-03–S-07, U-05–U-08 | Restore/death/progression tests, approved scoring policy. |
| M5 — WASM/itch.io delivery | E-14 and approved presentation scope | Browser release smoke test, credits, packaging, hosted draft verification and final playtest. |

### Acceptance checklist (initially unverified)

- [ ] All three input configurations work; Xbox and another controller tested if available.
- [ ] Character identity, traversal and device binding survive every exchange.
- [ ] Both characters collide correctly, remain visible, can reunite and backtrack.
- [ ] Mana, cooldown, projectile color and collision behavior match requirements.
- [ ] Absolute mappings, action swaps, ability exchange and release gating are correct.
- [ ] Trap and checkpoint activate exactly once; ring, slow motion and HUD agree with state.
- [ ] First human-authored level requires exchange; no known bypass or softlock.
- [ ] Both players must occupy goal simultaneously; reset is clean.
- [ ] Two humans complete first level without debug; duration and emotional response recorded.
- [ ] Required checks and locked release build pass; untested hardware/platforms explicitly listed.
- [ ] Human approval before expanding beyond MVP.

Evidence record template: `Requirement ID | Actual backlog task ID | Commit/build | Test method | Expected | Actual | Pass/Fail/Not tested | Evidence | Reviewer`.

## 12. Open decisions and provisional defaults

Do not treat these as additional confirmed requirements. They are nonblocking unless they prevent a testable implementation.

| Topic | Current working assumption / decision needed |
|---|---|
| Wrong-color projectile | Explicit bounce wording takes precedence provisionally over contradictory Q28 letter; one bounce proposed. |
| Mixed input and action buttons | Gamepad Witch, keyboard Druid; F/G, K/L, South/East proposed. |
| Movement and collision | Exact speed, collider size, deadzone, interaction range, camera margin and tile scale to tune. |
| Slow motion | 0.6 real seconds at 35%; overlapping duration policy not finalized. |
| Camera | 10% north bias; boundary padding and non-16:9 letterboxing proposed. |
| Simultaneous triggers | Stable object-ID ordering proposed; conflicting effects need deterministic test. |
| Projectile | Initial 12-tile range; exact speed/lifetime and reflection angle policy to tune. |
| Checkpoint | No fallback to older checkpoints; mana/cooldown snapshot and paired spawn positions proposed. |
| Presets | Exact per-level mappings, abilities and feature combinations authored by team. |
| Presentation | Final art, animation, audio, hazards/enemies and additional abilities deferred; countdown only with separate approval. |
| Platform | Native desktop remains supported; WASM browser distribution and a self-contained itch.io HTML5 ZIP are mandatory release targets. |
| Dependencies | Actual flake, Cargo manifests and pinned upstream compatibility require repository verification. |
| Production map | Human-owned; actual layout and solvability not yet verified. |

## 13. Source and decision index

Primary sources: original game concept, subsequent team clarifications and Q01–Q47 answers, existing AGENTS.md/README.md templates, and generated AGENTS.md/README.md/backlog.md design baseline. Latest explicit team answers override earlier suggestions. The following cross-reference preserves the questionnaire decisions:

- Q01–Q10: I-01–I-08, A-03, W-01 (join, devices, diagonals, fixed binding, own actions, facing, collision, speed, disconnect).
- Q11–Q21: F-01–F-12, I-09–I-10, U-01 (determinism, both players, stacking, absolute mapping, persistence, reset, traps, HUD, slow motion, release).
- Q22–Q29: A-01–A-09, F-05 (colors, slots, cooldown, mana, friendly collision, projectile consumption, bounce ambiguity, presets).
- Q30–Q37: L-01, W-03–W-08, L-06 (Tiled, width, backtracking, camera, goal, viewport, raster).
- Q38–Q47: F-07, S-01–S-07 (interaction, multiple checkpoints, paired restore, snapshot, charges, game over, start checkpoint, no retrigger).

External implementation references: https://github.com/adrien-bon/bevy_ecs_tiled/tree/main/examples/demo_topdown ; https://docs.rs/bevy_ecs_tiled/ ; https://github.com/MrLesk/Backlog.md . These are implementation references, not evidence that the game builds or meets requirements.
