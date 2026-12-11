# Bevy Nix Template - Contributor and AI Notes

Use the [README](./README.md) as the canonical quickstart and verification workflow. This file records project context and guidance for AI tools.

## Project Snapshot

- Rust `1.100.1` via `flake.nix`
- Bevy `0.20.1`
- 2D-first, game-free starter
- `src/main.rs` opens a 1280x720 window and spawns `Camera2d`

## Source Map

- `AGENTS.md`: project rules and architecture guidance
- `Cargo.toml`: package, Bevy dependency, and build features
- `flake.nix`: Nix development shells
- `justfile`: common project commands
- `.opencode/opencode.json`: OpenCode commands
- `ai/scripts/`: context generation and optional local Llama scripts
- `docs/ai/`: Bevy design and debugging references
- `src/main.rs`: starter app entrypoint

## AI Guidance

- Follow the user's requested scope. Keep this starter free of game mechanics unless the user asks for gameplay.
- Follow `AGENTS.md` and use Bevy `0.20.1` APIs.
- Check `docs/ai/bevy-source-index.md` for current official Bevy sources and migration guides.
- Read `ai/context/project-context.md` when available. It is generated and ignored by Git; do not hand-edit it.
- Refresh context after source or documentation changes with `just context` before context-heavy prompts.
- Local Llama scripts need host-installed `llama-cli` and a local model. See the README for setup details.

OpenCode commands are configured in `.opencode/opencode.json`.

<!-- BACKLOG.MD GUIDELINES START -->
<!-- backlog.md-instructions-version: 1.57.4 -->
## Backlog.md

This project tracks work, plans, documents, and decisions with Backlog.md. Before searching, creating, planning, implementing, or finishing tracked work, run `backlog agent-instructions` and read only the guide for your current step. Change Backlog records exclusively through the `backlog` CLI (`backlog <command> --help`), not by editing files under `backlog/` directly.
<!-- BACKLOG.MD GUIDELINES END -->
