# GameJam 26 — Agent Instructions

## Mission

Implement the local two-player cooperative game specified in README.md, starting with the MVP. All code, identifiers, comments, UI, tasks and documentation must be English. The root backlog.md is a bootstrap plan; the Backlog.md CLI ledger is authoritative after import.
Use the README as the canonical quickstart and verification workflow.
Target stack:

- Rust `1.100.1`
- Bevy `0.20.1`
- 2D first
- local assets in `assets/`

## Hard rules

- Use Bevy `0.20.1` APIs only.
- Prefer Bevy built-ins before adding third-party crates.
- Keep compile loop short. Small steps. Small diffs.
- No giant god-systems. Split logic into focused systems and plugins.
- Keep rendering, input, gameplay, UI, and debug concerns separate.
- New feature must include:
  - code change
  - short reason
  - how to run
  - what to test manually
- After code edits run, in order:
  1. `cargo fmt --all`
  2. `cargo check`
  3. `cargo clippy --workspace --all-targets --all-features -- -D warnings`
- If command fails, quote exact error.
- Do not migrate versions unless asked.
- Do not invent APIs. Check local files first, then docs index in `docs/ai/bevy-source-index.md`.

## Bevy design rules

- App setup in `main.rs` stays thin.
- Put features in plugins under `src/` when project grows.
- Use:
  - Components for entity data
  - Resources for singleton state
  - Events for loose coupling
  - States for game flow
- For temporary prototypes, prefer explicit code over macro cleverness.
- Keep startup systems idempotent where possible.
- Use `Name` on important entities in debug-heavy scenes.
- Asset paths relative to `assets/`.

## Architecture defaults

Use the following plugin boundaries:

- `src/game/` core gameplay plugin
- `src/player/` player components + systems
- `src/ui/` UI plugin
- `src/state/` app/game states
- `src/debug/` debug helpers

## Execution contract

- Read README.md and backlog.md, inspect the actual repository, then enter `nix develop`. Preserve existing flake, lockfiles, just recipes, AI tooling and native checks. Add Tiled and any required build tools through Nix; Rust dependencies belong in Cargo.toml/Cargo.lock. Do not install global tools or change toolchain versions silently.
- Import the bootstrap tasks once through the CLI, recording actual IDs and dependencies. Inspect existing tasks first; do not duplicate them. Follow the installed CLI guide and help rather than guessing flags. Work on one ready task at a time; record plan, acceptance criteria, test evidence and blockers. Do not mark untested hardware behavior as verified. Stop at milestone gates for review; do not implement post-MVP scope without approval.
- Run the inherited formatting/check/clippy sequence, then `cargo test --workspace` and relevant manual tests. Refresh `just context`. Keep diffs scoped; do not overwrite human-authored maps or unrelated changes.
- Use the upstream top-down example as a starter, not as the gameplay specification. Pin a compatible release or commit, retain MIT notices and asset attribution, document copied files and provenance. Remove mouse pathfinding, single-player assumptions and unnecessary highlighting/picking. Do not copy upstream dev dependencies wholesale.

## Gameplay architecture and invariants

- `input/`: stable PlayerId-to-device binding, raw input, neutral/release gates, absolute mapping, semantic intent. No gameplay system reads physical buttons. Controller identity never changes due to a feature.
- `player/`: immutable CharacterKind (Witch/Druid), body, position, facing, movement, character-specific traversal. Abilities are separate mutable slots; mana belongs to the character, not the slot.
- `world/`: Tiled adapter, validated LevelDefinition, stable object IDs, collision geometry, character-only traversal, barriers and goal. Do not use transient ECS entity IDs in snapshots. Tiled is the authored source; gameplay state is runtime-owned.
- `features/`: typed preset/effect definitions, one-shot triggers, atomic transaction for both players, mapping revision and feedback notification. Absolute movement mapping and action binding categories replace their previous values; ability swap exchanges current slots once. No randomization or input routing to other characters.
- `abilities/`: cast validation, cooldown, mana, projectile simulation and barrier hit resolution. Keep collision and projectile behavior independent of graphics.
- `camera/`: one fixed-width orthographic view, vertical follow with forward bias, hard visibility constraints; no zoom or teleport to solve separation.
- `checkpoint/`: checkpoint activation and later snapshot/restore; charges are outside restored state. `state/`: lobby, loading, playing, pause, level complete, later game over. `ui/`: HUD and overlays read gameplay state only. `debug/`: reset and diagnostics through normal game APIs.
- Use explicit ordered system sets: device lifecycle/raw sampling → release gating/mapping → movement and collision → interactions/trigger collection → atomic feature application → cast/projectile resolution → goal evaluation → camera/HUD. A feature invalidates pending affected intents; never cast with stale mappings. Use fixed-step gameplay where useful, preserve button edges across ticks, and use real time for pause UI/transition feedback. Resolve simultaneous triggers deterministically by stable ID; deduplicate same trigger and document ordering. Use Bevy 0.20.1 message/event semantics verified against local sources.
- Test pure mapping, camera constraints, collision, mana and feature transitions without rendering. Prefer simple swept/axis-resolved AABB or grid collision over adding a physics engine; prevent tunneling and resolve player collisions deterministically. Keep configuration typed and centralized; no speculative framework.
- Map load must finish and validate before spawning playable state. Disable gameplay during loading/pause. Reload clears old level entities and pending intents. Do not hot-reload live mutable gameplay state without an explicit reset.

## Review checklist

Before final answer:

- Is ECS layout sane?
- Are system names specific?
- Are queries minimal?
- Is state transition explicit?
- Is UI separate from gameplay?
- Are commands deferred only where needed?
- Is code Bevy-idiomatic for `0.20.1`?
- Did you list exact run/test commands?

## AI context files

Read when useful:

- `docs/ai/bevy-quick-reference.md`
- `docs/ai/bevy-project-patterns.md`
- `docs/ai/bevy-debug-playbook.md`
- `docs/ai/workshop-scope.md`
- `docs/ai/pixel-art-game-rules.md` when working on pixel-art visuals or presentation
- `.agents/skills/pixel-art-game/SKILL.md` when the user requests pixel-art game work
- `ai/context/project-context.md`

`ai/context/project-context.md` is generated and ignored. Do not edit it by hand. Refresh it with `just context` after source or documentation changes and before context-heavy prompts.

## Repository map

- `AGENTS.md`: project rules and architecture guidance
- `Cargo.toml`: package, Bevy dependency, and build features
- `flake.nix`: Nix development shells
- `justfile`: common project commands
- `.opencode/opencode.json`: OpenCode commands and instructions
- `ai/scripts/`: context generation and optional local Llama scripts
- `docs/ai/`: Bevy design and debugging references
- `src/main.rs`: thin app entrypoint; baseline window is 1280x720 with Camera2d

## AI workflow

- Local Llama scripts need host-installed `llama-cli` and a local model. See the README for setup details.

<!-- BACKLOG.MD GUIDELINES START -->
<!-- backlog.md-instructions-version: 1.57.4 -->
## Backlog.md

This project tracks work, plans, documents, and decisions with Backlog.md. Before searching, creating, planning, implementing, or finishing tracked work, run `backlog agent-instructions` and read only the guide for your current step. Change Backlog records exclusively through the `backlog` CLI (`backlog <command> --help`), not by editing files under `backlog/` directly.
<!-- BACKLOG.MD GUIDELINES END -->
