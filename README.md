# GameJam 26 — It’s a Feature, Not a Bug

Rust `1.100.1` and Bevy `0.20.1`. A local two-player top-down cooperative puzzle game. The existing template is the baseline; gameplay described below is the implementation target, not a claim that it already exists.

## Game design and MVP scope

Two players traverse a forest from south to north. Surprise, confusion and comic relief arise when a visible feature changes their controls and exchanges their abilities. Both must cooperate to finish. Target level duration is 30–120 seconds. MVP: one manually authored Tiled level, primitive visuals, two players, collision, shared camera, mana/projectiles, colored barriers, character-exclusive paths, one-shot traps, interactive checkpoints, feature feedback, HUD, goal and reset. No enemies, hazards causing death, countdown, highscore, final art or audio are required for MVP. Checkpoint activation is required now; full death/restore is a later milestone.

### Identity and input

Witch and Druid are permanent character identities; controllers never exchange characters. Witch initially casts red, Druid blue (level presets may override). Witch can cross witch-only chasm tiles; Druid can cross druid-only tunnel tiles. Traversal permissions are intrinsic and never swapped. Players have equal speed, collide with each other, and can move diagonally at normalized speed. Movement uses analog left stick or D-pad, with deadzone and no doubled input. Last actual nonzero mapped movement intent determines facing; default north. Cast and interact are separate remappable actions.

Supported configurations: two gamepads, one gamepad plus keyboard, or two keyboard players. First joined gamepad takes Witch, second Druid; in mixed mode keyboard takes Druid. Two keyboard players use WASD and arrows respectively. Explicit lobby mode selection prevents ambiguous binding; in the current lobby press 1 for two gamepads, 2 for gamepad plus keyboard, or 3 for two keyboards. Press South on a gamepad to join, then Space starts when both slots are ready. During play, the active left stick takes precedence over D-pad when outside the deadzone; keyboard and D-pad diagonals are normalized. Witch uses F to cast and G to interact; Druid uses K to cast and L to interact. Gamepads use South to cast and East to interact. These are fresh-press actions and do not repeat while held. Escape opens pause during play. Disconnect pauses the entire game; press South on a gamepad to rejoin the vacant player slot, release player controls, then press Space to resume. Never silently assign a different device. Test Xbox and another controller if available.

### Feature rules

All triggers are authored and deterministic, affect both players in one transaction (their mappings may differ), and can combine independent categories. Movement transformations are absolute relative to standard controls: identity, invert X/Y, rotations 90/180/270. Action mapping can exchange cast/interact buttons; ability swap exchanges current slots. Effects persist until replaced in their category or level exit; each level supplies an initial preset. Traps activate once on entry by either player; checkpoints activate once via interact in range. No activation by merely walking over a checkpoint. Both players must see a ring expanding from trigger to viewport edges, and slow motion during exchange. HUD shows full current directions and action bindings using arrows, labels and colors. On any mapping revision, the implementation clears pending actions and gates gameplay controls on both bound devices until sticks return to the deadzone and all movement/action buttons are released; actions then require a fresh press.

For movement mapping, +X is east/right and +Y is north/up. Rotate90 is counterclockwise in this coordinate system; each selected transform replaces the prior transform. The Cast/Interact permutation changes semantic actions for that player and never changes the device-to-player assignment.

### Combat and interaction

One cast slot per character now, extensible to four. Red projectile destroys one red barrier, blue one blue barrier; matching hit consumes projectile. Wrong-color hit reflects (Q28 said both A and “bounces”; use the explicit bounce wording provisionally). Proposed default: one reflection, then despawn on next solid hit; bounded lifetime, no player damage, no mana refund. Ordinary solid walls stop projectiles. Players do not block projectiles. Mana is separate per character, starts at 100%, costs 10 percentage points per successful cast, regenerates 3 points per gameplay second up to 100%; reject casts below 10. Cooldown 0.5 gameplay seconds, configurable. Swap does not reset mana or cooldown. No auto-fire by default. Interaction consumes no mana.

### Shared camera

Fixed 16:9 logical viewport, full screen on native 16:9 display; scale on resize, letterbox other ratios rather than distort. Fixed horizontal center and world width; level height varies. Camera target Y is midpoint of player centers plus positive northward look-ahead (10% viewport height). Clamp to level bounds and to the intersection of both players' feasible camera intervals, accounting for body extents and margins. For a player at y with half-height r and margin m, feasible camera Y is [y+r+m-H/2, y-r-m+H/2]. At level edges, relax the configured margin only as needed to keep both bodies visible. For maps shorter than the viewport, center the map and relax margins while keeping both bodies visible. If the players cannot fit together, camera framing reports the invalid constraint. At maximum separation, reject only movement that increases separation; movement toward partner remains possible. Resolve both proposed movements jointly, then camera; no smoothing that violates visibility. Allow backtracking. Both players must overlap the goal simultaneously; either may leave before completion.

### Checkpoints and later game flow

Multiple checkpoints per level; start is an implicit active checkpoint with three revives, no feature on initial spawn. A newly activated checkpoint becomes the current checkpoint, applies its feature once, then captures post-feature state. Later death of either player restores both at that checkpoint with the saved mappings, abilities, barriers and trigger states. Proposed snapshot includes mana/cooldown and authored safe spawn positions; clear transient projectiles. Each restore consumes one charge; the fourth death at the same checkpoint is game over. Charges never roll back. No fallback to older checkpoints (proposed); restore must not retrigger feature. Later title includes credits, level-number overlay, game-over screen (“You are dead”), restart and quit, top-three highscore plus own rank if outside top three. Score metric remains undecided. Level transition applies next preset; final victory screen is a minimal MVP completion overlay.

## Tiled authoring contract (v1)

Humans author production levels manually. The agent implements loading and validation and may maintain disposable fixtures; it must never generate or overwrite a production map. Use Tiled 1.12.2 and finite, orthogonal TMX maps. Production maps are 32 tiles wide and variable in height. Use 32x32 pixel tiles, matching the current `GameTuning` defaults of 32 world units per tile and a 32-tile viewport width. Changing those defaults requires updating and revalidating authored maps. Use grid-aligned rectangles with positive width and height; do not rotate gameplay objects or offset gameplay layers.

The upstream demo asset folder has been removed. The game uses a 32px nearest-neighbor derivative of the Kenney CC0 tilesheet in `assets/tilesets/`; its upstream source and copied license are documented there. `assets/fixtures/level-scroll.tmx` is the default start level and the base for future map work. `level-schema.tmx` and its tileset remain only for parser tests. Production levels are still human-authored under `assets/levels/`.

Save maps under `assets/levels/<level_name>.tmx`, external tilesets under `assets/tilesets/<tileset_name>.tsx`, and images at relative paths from their TSX. TMX references TSX with a relative path such as `../tilesets/forest.tsx`; never use absolute paths. Save in TMX format, not JSON or a Tiled World file. Add map properties `level_id` (a positive, stable integer) and `initial_preset_id` (a nonempty `snake_case` string). `level_id` is the runtime `LevelId` and scopes all object IDs in that map.

Tiled coordinates are pixels from the map's top-left, with positive Y downward. Rectangles use Tiled's top-left object origin; spawn markers are point objects at tile centers. `bevy_ecs_tiled` converts map and object positions to Bevy world coordinates and flips Y once. The map root uses `TilemapAnchor::Center`; gameplay layers have zero offsets. Gameplay code must use the converted world positions as-is and must not flip Y again. One tile is 32 Tiled pixels and 32 Bevy world units.

Create these layers in this order. `Ground` and `Decoration` are tile layers. `Collision`, `Traversal`, and `Gameplay` are object layers. Keep all gameplay rectangles grid-aligned and all spawn points at tile centers.

| Layer | Object class | Shape and properties |
|---|---|---|
| `Ground`, `Decoration` | - | Tile layers for visuals only; no gameplay properties. |
| `Collision` | `Solid` | Rectangle; blocks players and projectiles. No properties. |
| `Traversal` | `WitchOnly`, `DruidOnly` | Rectangle; blocks only the other character. No properties. |
| `Gameplay` | `Spawn` | Point at a tile center; `character` is the string `witch` or `druid`; exactly one of each per map. |
| `Gameplay` | `Barrier` | Rectangle; `color` is the string `red` or `blue`. |
| `Gameplay` | `Trap` | Nonzero rectangle; `feature_id` is a nonempty `snake_case` registry key. |
| `Gameplay` | `Checkpoint` | Nonzero rectangle; `feature_id` is a nonempty `snake_case` registry key. |
| `Gameplay` | `Respawn` | Point at a tile center; integer `checkpoint_id` references one `Checkpoint` object ID; `character` is `witch` or `druid`. Exactly one of each character per checkpoint. |
| `Gameplay` | `Goal` | One rectangle large enough for both colliding player bodies. No properties. |

Every object receives its numeric Tiled object ID automatically. IDs must be unique within a map, must not be manually changed or reused, and are paired with `level_id` at runtime. `Trap.feature_id` and `Checkpoint.feature_id` resolve in the typed feature registry. Map property `initial_preset_id` resolves in the level-preset registry; the preset supplies both players' movement/action mappings and starting abilities. Do not put script or behavior text in map properties.

Export and author workflow:

Start Tiled from the repository root with `nix develop -c tiled`. From an active Nix shell, run `tiled`.

1. Create or open a Tiled project rooted at `assets/`. The default level uses the co-op object classes and does not require importing reflected Bevy types.
2. Use File > Open File in Project to open `fixtures/level-scroll.tmx` and inspect the Ground, Decoration, Collision, Traversal, and Gameplay layers, relative tileset path, object classes, and spawn points. This is the default start level and the map to build on. `level-schema.tmx` is only for parser tests.
3. Create a finite orthogonal map with 32-pixel tiles, 32 columns, and the layer and object-class schema above. Add `level_id` and `initial_preset_id`, then save as `assets/levels/<level_name>.tmx`.
4. Keep the TSX and its PNG under `assets/tilesets/` with relative paths. For class and property names, follow the table exactly; the game validates these values when loading a level. The loader reads Tiled properties directly, so reflected Bevy types are not needed for these gameplay object classes.

The loader must reject unknown classes/properties, missing registry references, duplicate or missing spawns, invalid bounds, zero-area triggers, unsafe spawn geometry, insufficient goal capacity, and maps not 32 tiles wide. Diagnostics identify the map path and Tiled object ID. Destroyed barriers must disappear and stop blocking. Structural validation does not prove puzzle solvability; human playtesting remains required.

Level design: safe movement area → introduce colored barriers → character-exclusive split with reversed-color barriers and accessible checkpoint → visible movement-remapping trap → reunion and goal. Ensure each character has its own traversable route; provide a return route before any irreversible trigger, and prevent projectile bypass across corridors with solid separation. A mandatory swap must be necessary even if players backtrack or shoot from unexpected positions. Checkpoint must be reachable before the barriers; test both arrival orders, simultaneous trigger contact and wrong-side attempts. Human playtest is required; structural validation alone cannot prove solvability.

## Upstream starter and dependencies

Use [demo_topdown](https://github.com/adrien-bon/bevy_ecs_tiled/tree/main/examples/demo_topdown) from `bevy_ecs_tiled` 0.16.0 with Bevy 0.20.1. The upstream example is mouse-driven grid navigation for one player, not a controller-ready co-op game. Reuse its Tiled loading/property patterns and relevant interaction ideas, replacing navigation, input and camera. The project enables the `render`, `png`, and `user_properties` features and pins Tiled 1.12.2 in Nix. The plugin parses maps and converts coordinates; game-owned validation enforces this project's schema. No silent upgrades. Native desktop is MVP; WASM is a later build gate, with browser gamepad/fullscreen behavior and asset loading explicitly tested. References: [crate docs](https://docs.rs/bevy_ecs_tiled/latest/bevy_ecs_tiled/), [coordinate conventions](https://adrien-bon.github.io/bevy_ecs_tiled/design/coordinates.html), [Backlog.md](https://github.com/MrLesk/Backlog.md).

## Default gameplay map

Run the app with `nix develop -c cargo run`. The lobby shows `level-scroll.tmx`, and the same map loads when both players join. Both start in the south. Walk north and confirm the shared camera scrolls with the players. The map is 32 tiles wide by 40 high, so it is taller than the 18-tile camera view. Use WASD for the Witch and arrow keys for the Druid. Test the visible solid blocks, red and blue character-only paths, map edges, head-on player collision, and camera separation limit. Press Escape to pause, Space to resume, or Escape again to quit the game. Check the fullscreen view at 16:9, 4:3, and ultrawide sizes; 16:9 fills the display while other ratios use centered letterboxing. Run `cargo test --workspace --locked` for the fixture parser, relative tileset, movement, collision, traversal, and camera checks.

## Background music

`assets/Forest Frolic Loop.m4a` is the supplied source track from [Free Game Assets' CC0 music catalog](https://www.freegameassets.com/music). It remains unchanged; the game plays the Vorbis OGG copy at `assets/audio/forest_frolic_loop.ogg`. Music loops during gameplay, pauses outside gameplay, and resumes from its previous position. Audio is optional and a missing track does not block game startup. For a manual sound check, join the game, listen through a loop, press Escape to pause and Space to resume, and confirm music continues from its previous position.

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
