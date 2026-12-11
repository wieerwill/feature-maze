# Bevy Nix Template Agent Instructions

## Mission

Keep this repository a game-free Bevy and Nix starter. Add gameplay only when the user asks for it.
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

When adding real gameplay, move toward this split:

- `src/game/` core gameplay plugin
- `src/player/` player components + systems
- `src/ui/` UI plugin
- `src/state/` app/game states
- `src/debug/` debug helpers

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
- `src/main.rs`: app entrypoint; opens a 1280x720 window and spawns `Camera2d`

## AI workflow

- Local Llama scripts need host-installed `llama-cli` and a local model. See the README for setup details.

<!-- BACKLOG.MD GUIDELINES START -->
<!-- backlog.md-instructions-version: 1.57.4 -->
## Backlog.md

This project tracks work, plans, documents, and decisions with Backlog.md. Before searching, creating, planning, implementing, or finishing tracked work, run `backlog agent-instructions` and read only the guide for your current step. Change Backlog records exclusively through the `backlog` CLI (`backlog <command> --help`), not by editing files under `backlog/` directly.
<!-- BACKLOG.MD GUIDELINES END -->
