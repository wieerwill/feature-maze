# Bevy Nix Template

Rust `1.100.1` and Bevy `0.20.1`. This starter currently runs the `bevy_ecs_tiled` top-down demo with local maps, sprites, and a highlight shader in `assets/demo_topdown/`.

## Start

The recommended setup uses Nix:

```bash
nix develop
cargo run
```

The dev shell starts your configured login shell when available, so its usual startup files, aliases, and tools are loaded alongside the Nix development tools. The shell is not installed by this flake. Non-interactive commands such as `nix develop -c just context` continue to run directly in the development environment.

On macOS, install Xcode Command Line Tools if needed:

```bash
xcode-select --install
```

For a host-native setup, install Rust `1.100.1` with `rustfmt` and `clippy`, then check prerequisites with:

```bash
bash ./scripts/check-requirements.sh --mode native
```

## Plan, Code, Verify

Read `AGENTS.md` for project rules and `docs/ai/` for Bevy references. See `src/README.md` for the demo's components and controls.

Run the app while working:

```bash
cargo run
cargo watch -x run
```

Manually check that the outdoor map and player appear, hovering highlights a tile, and left-clicking moves the player. Click a crate to break it, walk onto a button to open its matching gates, and use the house door to switch maps. Run `cargo run --features debug` and press `F1` to toggle the optional inspector.

After Rust edits, run these checks in order:

```bash
cargo fmt --all
cargo check
cargo clippy --workspace --all-targets --all-features -- -D warnings
```

Build the release binary without the development dynamic-linking feature:

```bash
cargo build --release --no-default-features --locked
```

## Task Tracking

The Nix shell includes Backlog.md. In a clone, set the project name once:

```bash
backlog init "My Game"
```

Create tasks and view them in the terminal board or local browser:

```bash
backlog task create "Describe the work"
backlog board
backlog browser
```

Tasks are Markdown files under `backlog/` and belong in Git with the code. Backlog.md instructions are included in `AGENTS.md` for AI-assisted task workflows. Run `backlog instructions` for the human guide.

Codex users can invoke the optional Caveman response-style skill with `$caveman`; its instructions are in `.agents/skills/caveman/SKILL.md`.
Codex users can invoke the optional Ponytail coding skill with `$ponytail`; its instructions are in `.agents/skills/ponytail/SKILL.md`.

## Generated AI Context

`ai/context/project-context.md` is generated and ignored by Git. Do not edit it by hand. Rebuild it after source or documentation changes and before context-heavy AI prompts:

```bash
just context
```

## Optional Tools

ImageMagick, pngquant, and ffmpeg are available in a separate Nix shell:

```bash
nix develop .#assets
```

The local Llama scripts are optional and require a host installation of `llama.cpp` that provides `llama-cli`, plus a local GGUF model. Set the model path before using them:

```bash
export LLAMA_MODEL=/absolute/path/to/model.gguf
just ai-plan "add player movement with WASD"
just ai-fix "camera jitters when player moves"
just ai-review "review the ECS layout"
```

The default Nix shell does not install `llama-cli` or a model.

VS Code tasks are available in `.vscode/tasks.json`.
