# GameJam 26 — It’s a Feature, Not a Bug

Rust `1.100.1` and Bevy `0.20.1`. A local two-player top-down cooperative puzzle game. The existing template is the baseline; gameplay described below is the implementation target, not a claim that it already exists.

## Game design and MVP scope

Two players traverse a forest from south to north. Surprise, confusion and comic relief arise when a visible feature changes their controls and exchanges their abilities. Both must cooperate to finish. Target level duration is 30–120 seconds. MVP: one manually authored Tiled level, primitive visuals, two players, collision, shared camera, mana/projectiles, colored barriers, character-exclusive paths, one-shot traps, interactive checkpoints, feature feedback, HUD, goal and reset. No enemies, hazards causing death, countdown, highscore, final art or audio are required for MVP. Checkpoint activation is required now; full death/restore is a later milestone.

### Identity and input

Witch and Druid are permanent character identities; controllers never exchange characters. Witch initially casts red, Druid blue (level presets may override). Witch can cross witch-only chasm tiles; Druid can cross druid-only tunnel tiles. Traversal permissions are intrinsic and never swapped. Players have equal speed, collide with each other, and can move diagonally at normalized speed. Movement uses analog left stick or D-pad, with deadzone and no doubled input. Last actual nonzero mapped movement intent determines facing; default north. Cast and interact are separate remappable actions.

Supported configurations: two gamepads, one gamepad plus keyboard, or two keyboard players. First joined gamepad takes Witch, second Druid; in mixed mode keyboard takes Druid. Two keyboard players use WASD and arrows respectively. Explicit lobby mode selection prevents ambiguous binding; default proposed cast/interact keys are F/G and K/L, gamepad South/East. Space starts when both slots are ready; Escape quits from title or opens pause during play (proposed). Disconnect pauses the entire game; explicit rejoin restores the same slot, then resume after neutral input. Never silently assign a different device. Test Xbox and another controller if available.

### Feature rules

All triggers are authored and deterministic, affect both players in one transaction (their mappings may differ), and can combine independent categories. Movement transformations are absolute relative to standard controls: identity, invert X/Y, rotations 90/180/270. Action mapping can exchange cast/interact buttons; ability swap exchanges current slots. Effects persist until replaced in their category or level exit; each level supplies an initial preset. Traps activate once on entry by either player; checkpoints activate once via interact in range. No activation by merely walking over a checkpoint. Both players must see a ring expanding from trigger to viewport edges, and slow motion during exchange. HUD shows full current directions and action bindings using arrows, labels and colors. Inputs held during a change must be released (analog returns to deadzone) before that control is interpreted again; require fresh action press, discard queued stale intents. Unaffected controls may continue only if not part of the affected mapping; proposed conservative default is to gate all gameplay controls on both devices at every exchange.

### Combat and interaction

One cast slot per character now, extensible to four. Red projectile destroys one red barrier, blue one blue barrier; matching hit consumes projectile. Wrong-color hit reflects (Q28 said both A and “bounces”; use the explicit bounce wording provisionally). Proposed default: one reflection, then despawn on next solid hit; bounded lifetime, no player damage, no mana refund. Ordinary solid walls stop projectiles. Players do not block projectiles. Mana is separate per character, starts at 100%, costs 10 percentage points per successful cast, regenerates 3 points per gameplay second up to 100%; reject casts below 10. Cooldown 0.5 gameplay seconds, configurable. Swap does not reset mana or cooldown. No auto-fire by default. Interaction consumes no mana.

### Shared camera

Fixed 16:9 logical viewport, full screen on native 16:9 display; scale on resize, letterbox other ratios rather than distort. Fixed horizontal center and world width; level height varies. Camera target Y is midpoint of player centers plus positive northward look-ahead (proposed 10% viewport height). Clamp to level bounds and to the intersection of both players’ feasible camera intervals, accounting for body extents and margins. For a player at y with half-height r and margin m, feasible camera Y is [y+r+m-H/2, y-r-m+H/2]. At maximum separation, reject only movement that increases separation; movement toward partner remains possible. Resolve both proposed movements jointly, then camera; no smoothing that violates visibility. At level ends reserve padding or relax margin only where explicitly documented; never hide a player. Allow backtracking. Both players must overlap the goal simultaneously; either may leave before completion.

### Checkpoints and later game flow

Multiple checkpoints per level; start is an implicit active checkpoint with three revives, no feature on initial spawn. A newly activated checkpoint becomes the current checkpoint, applies its feature once, then captures post-feature state. Later death of either player restores both at that checkpoint with the saved mappings, abilities, barriers and trigger states. Proposed snapshot includes mana/cooldown and authored safe spawn positions; clear transient projectiles. Each restore consumes one charge; the fourth death at the same checkpoint is game over. Charges never roll back. No fallback to older checkpoints (proposed); restore must not retrigger feature. Later title includes credits, level-number overlay, game-over screen (“You are dead”), restart and quit, top-three highscore plus own rank if outside top three. Score metric remains undecided. Level transition applies next preset; final victory screen is a minimal MVP completion overlay.

## Tiled authoring contract (proposed v1)

Humans author production levels manually. Agent provides loader, validation, schema documentation and a tiny disposable integration fixture only; never generate or overwrite production maps. Use finite orthogonal TMX maps, local TSX/PNG dependencies, fixed width, variable height, grid-aligned rectangles. Paths relative to assets; no absolute paths. Start with one map under `assets/levels/`; manifest or typed registry defines order and initial preset. Use one coordinate conversion boundary: Tiled Y-down to Bevy Y-up; verify object origin, anchor, tile size and world bounds against fixture. Do not double-convert spawned transforms.

| Layer / object class | Required data |
|---|---|
| Ground / Decoration | Visual tiles only |
| Collision / Solid | Grid-aligned blocking rectangles or documented solid tile layer |
| Traversal / WitchOnly, DruidOnly | Rectangular areas passable only by named character |
| Gameplay / Spawn | `character` = witch or druid; exactly one each |
| Gameplay / Barrier | `color` = red or blue; rectangle |
| Gameplay / Trap | `feature_id`; visible rectangle/line represented by nonzero trigger area |
| Gameplay / Checkpoint | `feature_id`; interaction area; safe paired respawn markers for later restore |
| Gameplay / Goal | Exactly one rectangular goal, enough space for both colliding bodies |

Use stable Tiled object IDs scoped by level. Typed feature registry references IDs from map properties; initial presets include both movement/action mappings and starting abilities. Validate unknown classes/properties, missing references, duplicate spawns, invalid bounds, zero-area triggers, inaccessible spawn geometry, goal capacity and fixed width. Report map path and object ID. Avoid arbitrary scripts in map properties. Document exact accepted schema and export workflow once dependency is pinned. Keep barrier visuals tied to runtime state; destroyed barrier must disappear and cease blocking.

Level design: safe movement area → introduce colored barriers → character-exclusive split with reversed-color barriers and accessible checkpoint → visible movement-remapping trap → reunion and goal. Ensure each character has its own traversable route; provide a return route before any irreversible trigger, and prevent projectile bypass across corridors with solid separation. A mandatory swap must be necessary even if players backtrack or shoot from unexpected positions. Checkpoint must be reachable before the barriers; test both arrival orders, simultaneous trigger contact and wrong-side attempts. Human playtest is required; structural validation alone cannot prove solvability.

## Upstream starter and dependencies

Use [demo_topdown](https://github.com/adrien-bon/bevy_ecs_tiled/tree/main/examples/demo_topdown) from `bevy_ecs_tiled`. The upstream example is mouse-driven grid navigation for one player, not a controller-ready co-op game. Reuse its Tiled loading/property patterns and relevant interaction ideas, replacing navigation, input and camera. Upstream compatibility documentation lists Bevy 0.20 with bevy_ecs_tiled 0.14–0.16; select and pin a matching revision after checking local Cargo metadata, example availability and feature flags. Preserve Rust 1.100.1 / Bevy 0.20.1 from template. No silent upgrades. Verify one Bevy version in dependency tree. Add Tiled editor to Nix shell if absent. Native desktop is MVP; WASM is a later build gate, with browser gamepad/fullscreen behavior and asset loading explicitly tested. References: [crate docs](https://docs.rs/bevy_ecs_tiled/latest/bevy_ecs_tiled/), [coordinate conventions](https://adrien-bon.github.io/bevy_ecs_tiled/design/coordinates.html), [Backlog.md](https://github.com/MrLesk/Backlog.md).

## Starter render fixture

Run the app with `nix develop -c cargo run`. The native window should show the centered, colored tile fixture loaded from `assets/fixtures/starter.tmx` by `bevy_ecs_tiled`; this disposable fixture is separate from human-authored levels. Run `cargo test --workspace --locked` to check the TMX dimensions, relative tileset, and fixture property.

## Provisional tuning and open decisions

Use centralized defaults for speed (e.g. 4 tiles/s), tile size (32 world units), viewport (e.g. 32×18 tiles), margin (one tile), slow motion (0.35× for 0.6 real seconds), projectile speed/range (e.g. 8 tiles/s, 1.5 gameplay seconds), interaction range (one tile), deadzone (0.2). These are implementation defaults, not user-approved balance values. Confirm Q28 reflection behavior, action keys, simultaneous trigger ordering, checkpoint fallback/restore details, score metric and target release platform before final release; none except dependency compatibility and a playable human map blocks core MVP work. Keep these decisions visible in Backlog.md.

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

Read `AGENTS.md` for project rules and `docs/ai/` for Bevy references. Follow the MVP scope and milestone gates in `backlog.md`.

Run the app while working:

```bash
cargo run
cargo watch -x run
```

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
backlog init "GameJam 26"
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
