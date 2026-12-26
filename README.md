# GameJam 26 — It’s a Feature, Not a Bug

Rust `1.100.1` and Bevy `0.20.1`. A local two-player top-down cooperative puzzle game. The existing template is the baseline; gameplay described below is the implementation target, not a claim that it already exists.

## Feature Maze start menu

Run `nix develop -c cargo run`. The start menu keeps both players’ assignments and readiness visible over the first level. Two gamepads is selected by default so both players can join immediately. Click another mode or use the shortcuts below. The shared keyboard layout supports two players on one keyboard. Each gamepad must join with its own South button.

| Action | Keyboard | Gamepad |
| --- | --- | --- |
| Two gamepads | 1 | D-pad left |
| Gamepad + keyboard | 2 | D-pad up |
| Shared keyboard | 3 | D-pad right |
| Start when both players are ready | Space | Start |
| Pause | Escape | Start |
| Resume | Space | Start |
| Restart Game | R | West (X on Xbox) while paused |
| Return to Lobby from pause | L | East (B on Xbox) |
| Credits | C | North |
| Close credits | Escape | East |
| Quit from start or pause (desktop) | Escape | Select |

A short click confirms an accepted menu button or its keyboard or gamepad shortcut. Try **Credits**, **Back**, **Shared keyboard** and **Start Game**, then pause and choose **Resume**. Listen for one click each. Hovering, holding a shortcut and trying to start before both players are ready should produce no extra clicks.

For a menu check, try Start before joining, then join with both gamepads without selecting a mode. Test each layout. Disconnect a joined pad and confirm Start stays unavailable until a replacement joins. Open Credits and check that setup stays unchanged and Escape closes the overlay. Start with the mouse, keyboard and controller in separate runs. Check that the menu disappears during loading and the gameplay HUD appears in play. Inspect the menu at 720p, 1080p, 4:3 and ultrawide.

### Read the gameplay HUD

Each bottom panel shows a player’s portrait, mana and current spell. Read the cross by the direction you **want to move**. If the top key says D, press D to move up. On a gamepad the arrows show which way to push the stick or D-pad. The key beside **CAST** fires the named spell.

Run `nix develop -c cargo run`, press 3 then Space, and cast with F and K. Check that the blue bars and percentages drop and refill. After a control change, release the keys and try each direction on the cross. When spells swap, the portraits and mana stay with their players.

### Compare run times

The top-right HUD shows **COUNTDOWN** for the time left on timed levels and **TOTAL** for elapsed time across all levels. TOTAL counts real play time, including slow motion and failed attempts. It stops during pauses and loading. The [victory menu](#victory-and-local-leaderboard) shows the final TOTAL. Restarting the game or returning to the lobby clears it.

Run `nix develop -c cargo run`, press 3 and then Space. Pause with Escape and check that both clocks freeze. Resume with Space. Finish a level or let COUNTDOWN run out and check that COUNTDOWN resets while TOTAL continues. Press R to start again at Level 1 with TOTAL at 0:00.

### Victory and local leaderboard

Bring both players into the same final goal at the same time. The victory menu replaces the HUD over the frozen maze. **Start at Level 1 to compete.** A later start shows your TOTAL and the saved leaderboard, with no option to submit a score.

The fastest TOTAL wins. The game drops fractional seconds, so 1:10.1 and 1:10.9 tie. The earlier submission ranks higher. Each saved run counts separately, even if the team name repeats. The board shows the three fastest times and highlights your result. If you finish below third, your rank appears in a separate row.

#### Save a score

1. Type a team name in the focused field. Use up to 20 ASCII letters, digits, spaces, hyphens or apostrophes. The game trims outer spaces and rejects blank names. Backspace removes the last character.
2. Check the highlighted preview as you type. On an empty board, only rank #1 appears. You can also click the on-screen keys or use the D-pad and South (A). **SP** inserts a space and **Del** removes the last character.
3. Click **Save Score**, press Enter in the field or press Start. Wait for **Score saved**. The editor closes after one successful save. Leaving before you save discards the preview.

While typing, R and L enter letters. Press Escape to leave the field and enable the shortcuts below. Enter or a click in the field resumes editing. Gamepad shortcuts and menu buttons work even while typing.

| Action | Keyboard | Gamepad |
| --- | --- | --- |
| Play Again from Level 1 with the same players | R | West (X) |
| Return to Lobby to change players | L | East (B) |
| Quit on desktop | Escape | Select |

**Play Again** requires both players to be connected with movement and cast controls released. If a gamepad disconnects, press South (A) on a replacement to rejoin, then release it. You can still return to the lobby with a missing gamepad.

See [Leaderboard storage and verification](#leaderboard-storage-and-verification) for save locations, errors and test commands.

### Pause menu

Press Escape or Start during play. Pause and bound gamepad loss take priority over goal completion, timeout, restart and debug reset on the same frame. The game and countdown freeze behind a compact panel that uses the start menu’s buttons. Click Resume or press Space or Start once both players have released movement and cast controls. On desktop, click Quit or press Escape or Select to exit the game.

Press R during play to start over with the same players. While paused, release both players’ controls and choose **Restart Game**, press R or use gamepad West. This discards the current run and loads Level 1 with its full countdown. To check it, run `nix develop -c just level 3`, start with 3 then Space, wait a few seconds, pause and restart. Both characters should appear at the Level 1 starts with 60 seconds on the clock.

Choose **Return to Lobby**, press L or use gamepad East while paused to end the run and change the control setup. This works even if a gamepad is missing. Check that the lobby keeps connected players, shows the Level 1 preview without the gameplay HUD, and starts a fresh Level 1 run when both players are ready.

To check the menu, hold a movement key while pausing. Resume should stay dim and ignore clicks. Release the key and confirm that a fresh click resumes play. Unplug a joined gamepad during play or while the level loads. The pause menu should show “Gamepad lost” once the level is in play. Press South on a replacement to rejoin, then release it before resuming. Unplugging an unassigned gamepad should leave play uninterrupted. Check that the panel stays centered at 720p, 1080p, 4:3 and ultrawide, and that the HUD stays in place through repeated pauses.

### Start at a specific level

Run `just level 3` inside the Nix shell to play Level 3 without completing earlier levels. The equivalent command from the repository root is shown below.

```bash
nix develop -c just level 3
```

Check that the menu previews Level 3, then press 3 for shared keyboard and Space to start. Both characters should spawn in Level 3. Run `just run` for the usual Level 1 start.

The recipe checks that the map exists before starting the game. It sets `FEATURE_LABYRINTH_LEVEL=levels/level-003.tmx` for this run only. If you set the variable directly, use a TMX path relative to `assets/`. An unsupported or missing path logs a warning and uses Level 1.

## Game design and MVP scope

Two players traverse a forest from south to north. Surprise, confusion and comic relief arise when a visible feature changes their controls and exchanges their abilities. Both must cooperate to finish. Target level duration is 30–120 seconds. MVP: one manually authored Tiled level, primitive visuals, two players, collision, shared camera, mana/projectiles, colored barriers, character-exclusive paths, one-shot traps, interactive checkpoints, feature feedback, HUD, goal and reset. No enemies, hazards causing death, highscore, final art or audio are required for MVP. Checkpoint activation is required now; full death/restore is a later milestone.

### Identity and input

Witch and Druid are permanent character identities; controllers never exchange characters. Witch initially casts red, Druid blue (level presets may override). Witch can cross witch-only chasm tiles; Druid can cross druid-only tunnel tiles. Traversal permissions are intrinsic and never swapped. Players have equal speed, collide with each other, and can move diagonally at normalized speed. Movement uses analog left stick or D-pad, with deadzone and no doubled input. Last actual nonzero mapped movement intent determines facing; default north. Cast is the only action button; checkpoints and door buttons trigger automatically when a player enters their range, with no interact button.

Supported configurations: two gamepads, one gamepad plus keyboard, or two keyboard players. First joined gamepad takes Witch, second Druid; in mixed mode keyboard takes Druid. Two keyboard players use WASD and arrows respectively. Explicit lobby mode selection prevents ambiguous binding; in the start menu press 1 (or D-pad left) for two gamepads, 2 (or D-pad up) for gamepad plus keyboard, or 3 (or D-pad right) for two keyboards. Press South on a gamepad to join, then Space or Start starts when both slots are ready. During play, the active left stick takes precedence over D-pad when outside the deadzone; keyboard and D-pad diagonals are normalized. Witch uses F to cast; Druid uses K to cast. Gamepads use South to cast. Casting is a fresh-press action and does not repeat while held. Escape or Start opens pause during play. Disconnect pauses the entire game; press South on a gamepad to rejoin the vacant player slot, release player controls, then press Space or Start to resume. On desktop, Escape or Select quits while paused. Never silently assign a different device. Test Xbox and another controller if available.

The supplied top-down sheet at `assets/spritesheet.png` is preserved as the source; the game uses its normalized `assets/player-characters.png` atlas. Witch is on the first row and Druid on the second; each row starts with an idle frame, and the remaining frames cycle while moving. Characters rotate to face their last movement direction and retain that facing while idle.

### Feature rules

All triggers are authored and deterministic, affect both players in one transaction (their mappings may differ), and can combine independent categories. Movement transformations are absolute relative to standard controls: identity, invert X/Y, rotations 90/180/270. Ability swap exchanges current slots. Effects persist until replaced in their category or level exit; each level supplies an initial preset. Traps activate once on entry by either player; checkpoints activate once when either player enters their interaction range. Both players must see a ring expanding from trigger to viewport edges, and slow motion during exchange. Each successful feature transaction sets gameplay speed to 0.35x for 0.6 real seconds; a new effect refreshes that window without stacking the speed change. The window expires in real time during pause, while pause keeps gameplay stopped. HUD shows full current directions and action bindings using arrows, labels and colors. On any mapping revision, the implementation clears pending actions and gates gameplay controls on both bound devices until sticks return to the deadzone and all movement/action buttons are released; actions then require a fresh press. Requests collected in one update commit by ascending stable trigger ID (level ID, then object ID). Repeated requests for the same trigger and feature commit once. If one trigger ID arrives with conflicting feature IDs in the same update, that trigger is skipped.

For movement mapping, +X is east/right and +Y is north/up. Rotate90 is counterclockwise in this coordinate system; each selected transform replaces the prior transform.

### Combat and interaction

One cast slot per character now, extensible to four. Red projectile destroys one red barrier, blue one blue barrier; a matching hit consumes the projectile. A wrong-color hit leaves the barrier intact and provisionally reflects the shot once; the next solid hit consumes it. Q28 remains unapproved because its letter choice conflicts with its explicit bounce wording; the provisional behavior is recorded in Backlog decision-1. Projectiles have bounded lifetime and range, deal no player damage, and do not refund mana. Ordinary solid walls stop them; players do not block them. Mana is separate per character, starts at 100%, costs 10 percentage points per successful cast, regenerates 3 points per gameplay second up to 100%; reject casts below 10. Cooldown 0.5 gameplay seconds, configurable. Swap does not reset mana or cooldown. No auto-fire by default. Interaction consumes no mana.

### Shared camera

Fixed 16:9 logical viewport, full screen on native 16:9 display; scale on resize, letterbox other ratios rather than distort. Fixed horizontal center and world width; level height varies. Camera target Y is midpoint of player centers plus positive northward look-ahead (10% viewport height). Clamp to level bounds and to the intersection of both players' feasible camera intervals, accounting for body extents and margins. For a player at y with half-height r and margin m, feasible camera Y is [y+r+m-H/2, y-r-m+H/2]. At level edges, relax the configured margin only as needed to keep both bodies visible. For maps shorter than the viewport, center the map and relax margins while keeping both bodies visible. If the players cannot fit together, camera framing reports the invalid constraint. At maximum separation, reject only movement that increases separation; movement toward partner remains possible. Resolve both proposed movements jointly, then camera; no smoothing that violates visibility. Allow backtracking. Both players must overlap the goal simultaneously; either may leave before completion.

### Checkpoints and later game flow

Multiple checkpoints per level; start is an implicit active checkpoint with three revives, no feature on initial spawn. A newly activated checkpoint becomes the current checkpoint, applies its feature once, then captures post-feature state. Later death of either player restores both at that checkpoint with the saved mappings, abilities, barriers and trigger states. Proposed snapshot includes mana/cooldown and authored safe spawn positions; clear transient projectiles. Each restore consumes one charge; the fourth death at the same checkpoint is game over. Charges never roll back. No fallback to older checkpoints (proposed); restore must not retrigger feature. Later additions include a level-number overlay, game-over screen (“You are dead”), restart and quit. Level transitions apply the next preset. The final goal opens the victory menu and local leaderboard.

## Tiled authoring contract (v1)

Humans author production levels manually. The agent implements loading and validation and may maintain disposable fixtures. With explicit user authorization, it may make minimal gameplay-object edits to existing production maps; it must not generate or replace a production map. Use Tiled 1.12.2 and finite, orthogonal TMX maps. Production maps are 32 tiles wide and variable in height. Use 32x32 pixel tiles, matching the current `GameTuning` defaults of 32 world units per tile and a 32-tile viewport width. Changing those defaults requires updating and revalidating authored maps. Use grid-aligned rectangles with positive width and height; do not rotate gameplay objects or offset gameplay layers.

The upstream demo asset folder has been removed. The game uses a 32px nearest-neighbor derivative of the Kenney CC0 tilesheet in `assets/tilesets/`; its upstream source and copied license are documented there. The existing numbered maps `level-001.tmx` through `level-004.tmx` are the production progression set in `assets/levels/`, with `level-001.tmx` as the default start level. `level-schema.tmx` and its tileset remain only for parser tests. The next production level continues the sequence at `level-005.tmx`.

Save production maps under `assets/levels/level-XXX.tmx`, continuing the sequence after the existing progression set (the next map is `level-005.tmx`). Store external tilesets under `assets/tilesets/<tileset_name>.tsx` and images at paths relative to their TSX. TMX references TSX with a relative path such as `../tilesets/forest.tsx`; never use absolute paths. Save in TMX format, not JSON or a Tiled World file. Add map properties `level_id` (a positive, stable integer) and `initial_preset_id` (a nonempty `snake_case` string). `level_id` is the runtime `LevelId` and scopes all object IDs in that map. Optional int property `time_limit_seconds` (positive) sets the per-attempt countdown shown at the top right of the HUD; when it reaches zero the level reloads from its authored start. Omit it for an untimed level. The countdown runs on real time and freezes while paused.

To select background music, add an optional **string** map property named `music` in Tiled. Enter an existing Vorbis `.ogg` file relative to `assets/`, such as `audio/forest_frolic_loop.ogg`. Omit the property for a silent level. Level validation reports the TMX path if this property is empty, uses an absolute path, contains backslashes or `..` path segments, or names a missing file or a file with another extension.

Tiled coordinates are pixels from the map's top-left, with positive Y downward. Rectangles use Tiled's top-left object origin; spawn markers are point objects at tile centers. `bevy_ecs_tiled` converts map and object positions to Bevy world coordinates and flips Y once. The map root uses `TilemapAnchor::Center`; gameplay layers have zero offsets. Gameplay code must use the converted world positions as-is and must not flip Y again. One tile is 32 Tiled pixels and 32 Bevy world units.

Create these layers in this order. `Ground` and `Decoration` are tile layers. `Collision`, `Traversal`, and `Gameplay` are object layers. Keep all gameplay rectangles grid-aligned and all spawn points at tile centers.

| Layer | Object class | Shape and properties |
|---|---|---|
| `Ground`, `Decoration` | - | Tile layers for visuals only; no gameplay properties. |
| `Collision` | `Solid` | Rectangle; blocks players and projectiles. No properties. |
| `Traversal` | `WitchOnly`, `DruidOnly` | Rectangle; blocks the other character and that character's projectiles. No properties. |
| `Gameplay` | `Spawn` | Point at a tile center; `character` is the string `witch` or `druid`; exactly one of each per map. |
| `Gameplay` | `Barrier` | Rectangle; `color` is the string `red` or `blue`. |
| `Gameplay` | `Destructible` | Rectangle; `color` is the string `red` or `blue`. Paint its visible tiles on `Decoration` within the rectangle. A matching hit hides every decoration tile in that footprint and reveals `Ground`. The rectangle itself is invisible. The stone uses barrier semantics: it blocks players and projectiles, is destroyed by a matching hit, and wrong-color hits follow the provisional reflect rule. |
| `Gameplay` | `Door` | Exactly one 32x32 rectangle; `color` is `red` or `blue`. Starts closed and blocks players and projectiles. When opened it becomes invisible and passable. |
| `Gameplay` | `Button` | Exactly one 32x32 rectangle; positive integer `door_id` references a `Door` object ID in this map. Either player triggers it by entering the configured interaction range. Pressing toggles the door, and every button linked to that door shows the same pressed state. |
| `Gameplay` | `Trap` | Nonzero rectangle; `feature_id` is a nonempty `snake_case` registry key. |
| `Gameplay` | `Checkpoint` | Nonzero rectangle; `feature_id` is a nonempty `snake_case` registry key. |
| `Gameplay` | `Respawn` | Point at a tile center; integer `checkpoint_id` references one `Checkpoint` object ID; `character` is `witch` or `druid`. Exactly one of each character per checkpoint. |
| `Gameplay` | `Goal` | Rectangle large enough for both colliding player bodies. Optional string `destination` names a sibling TMX file such as `level-002.tmx`; both players must overlap the same goal to load it. Omit the property for the final goal. Multiple goals may use different destinations. |

Every object receives its numeric Tiled object ID automatically. IDs must be unique within a map, must not be manually changed or reused, and are paired with `level_id` at runtime. `Trap.feature_id` and `Checkpoint.feature_id` resolve in the deterministic typed feature registry. Its `invert_controls` entry applies the same absolute 180-degree movement transform to both players; `swap_abilities` exchanges their current slots. Each feature definition stores independent optional movement and action replacements for both players plus an optional shared ability exchange; an omitted category preserves its current state. Map property `initial_preset_id` resolves in the same registry. `intro_default` assigns red to Witch and blue to Druid, while `alternate_colors` reverses those slots without changing character identity. Do not put script or behavior text in map properties.

The `door-controls` image-collection tileset provides a red closed door, blue closed door, unpressed button, and pressed button. Add `Door` and `Button` rectangles to the `Gameplay` object layer; each button's `door_id` must match the Tiled object ID of a door in the same map. A door starts closed. Buttons toggle the door once each time a player enters range of them (standing there does not repeat the toggle), and all linked buttons track whether it is open. See `assets/fixtures/doors.tmx` for a disposable example with two colors and linked buttons.

To edit the fixture, run `nix develop .#assets -c tiled assets/fixtures/doors.tmx`. To play it, run `nix develop -c just door-preview`. Walk against a closed door, then walk up to a linked button. The door should disappear and allow passage; the linked buttons should show the pressed state. Use another linked button to close it and verify collision returns. Repeat for the other color and press linked buttons simultaneously to confirm one toggle.

Export and author workflow:

Start Tiled from the repository root with `nix develop -c tiled`. From an active Nix shell, run `tiled`.

Terrain PNGs load through Bevy's asset server only when a level contains painted `Ground Terrain` cells, then remain available through shared image handles. Levels without terrain paint do not upload the individual textures or combined texture array. Each source sampler repeats on both axes with linear filtering and sRGB color interpretation; the global nearest filter for sprite art is unchanged. The supplied texture sources were visually checked as 2x2 repeats with no hard edge joins. Bevy's PNG loader supplies one mip level, so mipmap filtering is configured but currently inactive.

Terrain cells painted from the Tiled `Ground Terrain` Wang set are rendered in world space with one batched mesh per used terrain. Adjacent cells share texture coordinates, so the pattern does not restart at tile edges or move with the camera. The initial repeat period is six logical tiles and can be configured per terrain in the registry. Meshes render above the Tiled Ground layer and below Decoration and gameplay objects. Run `nix develop -c cargo run` to play. The human-authored `level-001.tmx` remains unchanged; the test-only `fixtures/level-schema.tmx` contains terrain stamps for automated mesh coverage. Use a disposable map when previewing painted terrain in game.

At level load, the authored terrain IDs also create a visual-only blend field. Samples within the configured boundary width receive smoothstep weights for adjacent terrains; each pair uses the wider of its two configured widths. Most terrain widths default to 0.4 logical tiles. Water, Mud, and Bog use shoreline widths of 0.45, 0.6, and 0.55 tiles. The field stores terrain IDs separately and does not change collision or traversal data.

When the renderer supports the required 2D texture arrays, a custom Bevy 0.20.1 `Material2d` samples the terrain textures and normalized blend weights in world space. Source images keep their sRGB formats and the shader combines their sampled linear colors. The existing per-terrain meshes remain underneath as a fallback if the texture array cannot be built or the custom material is unsupported; the level stays playable, but terrain boundaries may look hard. The blend material and weight image are level-specific; source image handles and the combined texture array are shared.

Memory estimate for `terrain-shoreline.tmx` (32x24 tiles): the ten 1024x1024 RGBA source images use 40 MiB, and the combined ten-layer texture array uses another 40 MiB. Its 1024x768 R8 weight image uses 7.5 MiB. The 768 terrain cells need about 78 KiB for mesh vertex and index data. Total terrain texture storage is about 87.5 MiB, excluding small asset and GPU alignment overhead. Each current production level has no painted `Ground Terrain` cells, so the lazy loader keeps these terrain textures and arrays unuploaded there.

Run the offscreen Metal comparison with `nix develop -c env WGPU_BACKEND=metal cargo test --locked world::terrain_blending::tests::offscreen_metal_terrain_modes_render_and_report_frame_times -- --ignored --nocapture --test-threads=1`. It renders the same 1024x768 terrain fixture at 1280x720 in flat-color and textured modes, with five fallback meshes and one blend overlay. Each mode gets 30 warmup frames and five measured batches of 120 frames; each batch waits for GPU work to finish. On Apple M5 Max (2026-12-13), the median was 2.014 ms/frame flat and 2.053 ms/frame textured. The medians differ by 1.9%, with overlapping batch ranges (1.945-2.203 ms flat, 2.016-2.193 ms textured); this run shows no material regression for the tested offscreen workload. It verifies offscreen Metal shader rendering and is not a full-window gameplay or GPU timestamp measurement.

Terrain transition edges use deterministic coarse and fine world-space noise, configured through the `TerrainBlendNoiseConfig` resource. Frequencies are cycles per tile; strengths are maximum tile-relative offsets before the transition-band cap. Its base seed is combined with the stable level ID. Noise offsets are limited to existing transition bands, so Tiled terrain data, collision, traversal, and narrow path centers do not change.

Authored primary terrain selects a woodland profile: Grass meadow adds Mossy Grass, Mossy Grass forest edge adds Lichen, Dark Grass forest adds Leaf Litter, Leaf Litter dense forest adds Dark Grass, Dirt forest path adds Leaf Litter, and Bog wetland adds Lichen. Automatic patches use deterministic world-space noise. Set `auto_variation_enabled` to `false` to disable them, or tune `patch_size_tiles` and `patch_coverage`; profiles only add compatible secondary textures to the authored primary. Run `cargo run` to inspect the production map, then reload it and move the camera to confirm the same terrain pattern remains in place.

The blended ground overlay adds deterministic, low-frequency brightness noise in map space to make the repeating source textures less grid-like. `TerrainBlendNoiseConfig` sets `brightness_frequency` in cycles per tile and `brightness_strength` as a maximum fractional change; defaults are about 0.167 and 0.06, for up to six-percent brightness variation. The frequency is one noise cell per six-tile texture repeat. Set the strength to zero to disable it. The stable level seed keeps the pattern fixed as the camera moves. The overlay renders below gameplay objects, which remain unaffected.

Shallow water uses `clear-shallow-water-001.png`, exposed wet banks use `bog-mud-001.png`, and vegetated bog uses `mossy-bog-mat-001.png`. Tune each terrain's `transition_width` in `TerrainTextureRegistry`; the wider value controls each pair. The existing coarse and fine world-space edge noise irregularizes these bands without changing traversal. `assets/fixtures/terrain-shoreline.tmx` is a test-only lake fixture with Mud and Bog banks, woodland overlap, a solid, and a Witch-only traversal object. Inspect it with `nix develop .#assets -c tiled assets/fixtures/terrain-shoreline.tmx`; automated tests confirm the authored collision and traversal geometry stays the same.

Regenerate the supplied ground-texture TSX metadata and combined Terrain Brush tileset with `nix develop .#assets -c just terrain-tiles`; run `nix develop .#assets -c just terrain-tiles-check` to verify repeatability, Tiled loading, and painting every registered terrain on an unsaved layer. The `Ground Terrain` Wang set offers every registered visual terrain with a source-derived swatch icon and stores its stable `terrain_id` on each tile. `level-001.tmx` references the set so it loads with the map. Open it with `nix develop .#assets -c tiled assets/levels/level-001.tmx`, choose `Ground Terrain` in Tiled's Terrain Sets view, then paint with the Terrain Brush. No existing production tiles are replaced.

#### Paint terrain in Tiled

1. Start with a disposable copy of a level or one of `assets/fixtures/terrain-junctions.tmx` and `assets/fixtures/terrain-shoreline.tmx`. For example, open the default map with `nix develop .#assets -c tiled assets/levels/level-001.tmx` or the junction fixture with `nix develop .#assets -c tiled assets/fixtures/terrain-junctions.tmx`.
2. If the map does not already list the Terrain Brush tileset, add the existing `../tilesets/terrain/terrain-brush.tsx` from Tiled. Let Tiled assign a free first GID; do not renumber other tilesets by hand.
3. Select the existing `Ground` tile layer, then select the `Ground Terrain` Wang set and a named terrain. Paint the ground cells you want to texture. `Ground Terrain` is the Wang set name, not a new map layer; the loader reads `terrain_id` properties from tiles on `Ground`.
4. Save the map and preview it with `nix develop -c just terrain-preview`. This opens the disposable schema fixture with all terrain types. The regular `cargo run` uses `assets/levels/level-001.tmx`.

For an existing map, keep a backup and add terrain stamps only where you want to replace the ground appearance. Leave `Decoration`, `Collision`, `Traversal`, `Gameplay`, object IDs, and spawn points intact. Terrain rendering is visual-only and does not change those gameplay layers. Maps with no `terrain_id` stamps continue using their existing Tiled ground and do not load terrain textures. The four production levels currently have no terrain stamps.

#### Source textures and stable IDs

The source mapping is `assets/tiles/terrain-registry.tsv`. These ten stable IDs are the complete Tiled palette supported by the current runtime:

| `terrain_id` | Source PNG | Transition width (tiles) | Configured compatible secondary IDs |
| --- | --- | ---: | --- |
| `grass` | `tiles/clover-ground-001.png` | 0.40 | `mossy_grass`, `dark_grass`, `dirt`, `leaf_litter` |
| `mossy_grass` | `tiles/mossy-meadow-grass-001.png` | 0.40 | `grass`, `bog`, `lichen` |
| `dark_grass` | `tiles/shadowed-grass-001.png` | 0.40 | `grass`, `mossy_grass`, `leaf_litter` |
| `mud` | `tiles/bog-mud-001.png` | 0.60 | `dirt`, `bog`, `water` |
| `water` | `tiles/clear-shallow-water-001.png` | 0.45 | `mud`, `bog` |
| `dirt` | `tiles/loamy-garden-earth-001.png` | 0.40 | `grass`, `mud`, `leaf_litter` |
| `bog` | `tiles/mossy-bog-mat-001.png` | 0.55 | `mud`, `water`, `mossy_grass`, `lichen` |
| `leaf_litter` | `tiles/brown-leaf-litter-001.png` | 0.40 | `grass`, `dark_grass`, `dirt` |
| `lichen` | `tiles/damp-emerald-lichen-001.png` | 0.40 | `mossy_grass`, `bog`, `dark_grass` |
| `mixed_ground` | `tiles/grass-to-dirt-001.png` | 0.40 | `grass`, `dirt` |

To register another source image without editing Rust, place a seamless PNG under `assets/tiles/` and change the path in the `terrain-registry.tsv` row for the stable ID it should represent. Keep the tab-separated header and one row per ID. The current renderer requires all ten registered images to have matching dimensions and pixel format; use the existing 1024x1024 RGBA sRGB format, with image width and height divisible by 32. The source should tile cleanly in a 2x2 repeat. Changing the manifest requires rebuilding the game because the runtime embeds it at compile time.

Then run `nix develop .#assets -c just terrain-tiles`. This regenerates each `terrain-<id>.tsx`, the previews, and `terrain-brush.tsx` with its swatches and Wang metadata. Do not edit generated TSX or brush PNG files by hand. Run `nix develop .#assets -c just terrain-tiles-check` to validate the PNGs, check repeatability, open the generated tilesets in Tiled, and paint all ten IDs on an unsaved layer. A new semantic ID is not a data-only extension today: the runtime enum, texture-array layer count, default registry, and Tiled palette are fixed in code, so adding an eleventh ID requires a code change.

#### Terrain rendering defaults

All source textures repeat with linear filtering in sRGB color space. Each terrain uses a repetition scale of 6.0 logical tiles and brightness multiplier of 1.0. The transition width is listed above; at a boundary the wider value from the two terrains controls the smoothstep blend. These values are runtime registry defaults, not Tiled properties; changing them requires a code change and rebuild.

| `TerrainBlendNoiseConfig` setting | Default | Meaning |
| --- | ---: | --- |
| `coarse_frequency` | 0.08 | Coarse edge noise frequency in cycles per tile |
| `fine_frequency` | 0.50 | Fine edge noise frequency in cycles per tile |
| `coarse_strength` | 0.08 | Coarse edge displacement in tile-relative units |
| `fine_strength` | 0.025 | Fine edge displacement in tile-relative units |
| `seed` | `0x6d2b79f5` | Base deterministic noise seed; combined with the level ID |
| `auto_variation_enabled` | `true` | Enables compatible woodland patches |
| `patch_size_tiles` | 6.0 | Approximate size of automatic patches in tiles |
| `patch_coverage` | 0.18 | Fraction of a profiled region eligible for its secondary texture |
| `brightness_frequency` | 0.167 | Brightness noise frequency in cycles per tile |
| `brightness_strength` | 0.06 | Maximum fractional brightness variation; zero disables it |

Automatic woodland profiles use only these primary-to-secondary pairs: meadow `grass` to `mossy_grass`; forest edge `mossy_grass` to `lichen`; forest `dark_grass` to `leaf_litter`; dense forest `leaf_litter` to `dark_grass`; forest path `dirt` to `leaf_litter`; wetland `bog` to `lichen`. They add deterministic visual variation without changing the authored IDs or gameplay geometry.

#### Validation, fallbacks, and asset licenses

A map `terrain_id` must match one of the ten IDs above; an unknown ID fails level validation with a map and tile diagnostic. On native builds, a missing registered texture path reports a diagnostic and resolves to the grass fallback. If the renderer cannot create the texture array or use the blend material, the underlying per-terrain meshes keep the level playable, but boundaries may look hard. Keep every registered image in the WASM package; the browser asset server loads the paths from the manifest.

The existing ground textures are from Free Game Assets' Painterly Fantasy Textures catalog, which labels that collection CC0; the source is recorded in `ASSET-CREDITS.txt`. Before adding an image from another source, verify its license permits redistribution with the game. Add its source, license, and required attribution to `ASSET-CREDITS.txt`, and retain any license file or notice supplied with it. Do not assume the existing CC0 notice applies to new artwork.

Every production level also loads the regular `ancient-courtyard-001` atlas as a 32x32 tileset. Paint its hard-edged wall art on `Decoration`; it is separate from the blended Ground Terrain set. Add matching objects on `Collision` wherever a painted wall should block movement. Run `nix develop .#assets -c just courtyard-tiles-check` to verify the atlas and map references.

### Terrain previews and diagnostics

The generated per-terrain previews and Tiled brush show the stable semantic IDs in their filenames and `terrain_id` properties. Open representative test maps in Tiled with `nix develop .#assets -c tiled assets/fixtures/terrain-junctions.tmx` or `nix develop .#assets -c tiled assets/fixtures/terrain-shoreline.tmx`. To inspect rendered terrain in the game, run `nix develop -c just terrain-preview`; this loads the validated all-terrain schema fixture. Debug builds also accept existing `.tmx` files below `assets/fixtures/` through the same launch setting. The game validates the map before play. Production maps are not changed.

In a debug build, F4 cycles through textured terrain, dominant semantic IDs, the selected blend-weight channel, and flat semantic colors. F5 advances the selected channel through the stable `TerrainId` order: grass, mossy_grass, dark_grass, mud, water, dirt, bog, leaf_litter, lichen, mixed_ground. The selected ID and view are logged to the console. Flat colors use the registered Wang palette, so they can be compared directly with textured terrain. F3 continues to show gameplay collision geometry. Release builds expose no diagnostic controls and keep textured rendering.

Texture repetition scales are configured in `TerrainTextureRegistry`; transition widths are configured in the same registry, and edge and brightness strengths are in `TerrainBlendNoiseConfig`. Adjust those values and restart the fixture preview with F6 to compare texture scale and transition strength. The diagnostic views add no lights, animation, or screen-space effects. They use the existing 1024x576 fixed view, 32-unit tiles, semantic palette, and terrain layer ordering.

1. Create or open a Tiled project rooted at `assets/`. The default level uses the co-op object classes and does not require importing reflected Bevy types.
2. Use File > Open File in Project to open `levels/level-001.tmx` and inspect the Ground, Decoration, Collision, Traversal, and Gameplay layers, relative tileset paths, object classes, and spawn points. This is the default start level and the map to build on. Choose the Terrain Brush and a terrain from the `Ground Terrain` set to paint on Ground. Use `fixtures/level-schema.tmx`, `fixtures/terrain-junctions.tmx`, and `fixtures/terrain-shoreline.tmx` for disposable parser and terrain preview work.
3. Create a finite orthogonal map with 32-pixel tiles, 32 columns, and the layer and object-class schema above. Add `level_id` and `initial_preset_id`, then save the next production map in order, starting with `assets/levels/level-005.tmx`.
4. Keep the TSX and its PNG under `assets/tilesets/` with relative paths. For class and property names, follow the table exactly; the game validates these values when loading a level. The loader reads Tiled properties directly, so reflected Bevy types are not needed for these gameplay object classes.

The loader must reject unknown classes/properties, invalid goal destinations, missing registry references, duplicate or missing spawns, invalid bounds, zero-area triggers, unsafe spawn geometry, insufficient goal capacity, and maps not 32 tiles wide. Diagnostics identify the map path and Tiled object ID. Destroyed barriers must disappear and stop blocking. Structural validation does not prove puzzle solvability; human playtesting remains required.

Level design: safe movement area → introduce colored barriers → character-exclusive split with reversed-color barriers and accessible checkpoint → visible movement-remapping trap → reunion and goal. Ensure each character has its own traversable route; provide a return route before any irreversible trigger, and prevent projectile bypass across corridors with solid walls or character-exclusive traversal. Projectiles stop at exclusive terrain their owner cannot enter. A mandatory swap must be necessary even if players backtrack or shoot from unexpected positions. Checkpoint must be reachable before the barriers; test both arrival orders, simultaneous trigger contact and wrong-side attempts. Human playtest is required; structural validation alone cannot prove solvability.

## Upstream starter and dependencies

Use [demo_topdown](https://github.com/adrien-bon/bevy_ecs_tiled/tree/main/examples/demo_topdown) from `bevy_ecs_tiled` 0.16.0 with Bevy 0.20.1. The upstream example is mouse-driven grid navigation for one player, not a controller-ready co-op game. Reuse its Tiled loading and coordinate patterns and relevant interaction ideas, replacing navigation, input and camera. The project enables the `render` and `png` features and pins Tiled 1.12.2 in Nix. The plugin parses maps and converts coordinates; the game-owned level loader parses and validates primitive Tiled properties against this project's schema. No silent upgrades. Native desktop remains supported and WASM browser distribution is mandatory for release. Test browser gamepad, fullscreen gesture, audio and asset loading on supported browsers before claiming those behaviors. References: [crate docs](https://docs.rs/bevy_ecs_tiled/latest/bevy_ecs_tiled/), [coordinate conventions](https://adrien-bon.github.io/bevy_ecs_tiled/design/coordinates.html), [Backlog.md](https://github.com/MrLesk/Backlog.md).

## Default gameplay map

Run the app with `nix develop -c cargo run`. The lobby shows `level-001.tmx`, and the same map loads when both players join. Both start in the south. Walk north and confirm the shared camera scrolls with the players. The 32-by-40 map includes solid obstacles, Witch-only and Druid-only passages, reversed-color barriers, an ability-exchange checkpoint, and a control-inversion trap. Use WASD for the Witch and arrow keys for the Druid. Cross each single-character passage with the matching character and confirm the other character is blocked. Reach and activate the checkpoint before the required gates; without the ability exchange neither player can reach the goal. After the exchange, the Witch opens the blue gate in her route and the Druid opens the red gate in his route. Confirm a projectile from the other character stops at the exclusive passage instead of opening that gate. Also test the trap, map edges, head-on player collision, and camera separation limit. Press Escape to pause, then Space to resume or Escape to quit the game. Check the fullscreen view at 16:9, 4:3, and ultrawide sizes; 16:9 fills the display while other ratios use centered letterboxing. Run `cargo test --workspace --locked` for production map parsing, relative tileset loading, movement, collision, traversal, and camera checks.

Near the south starts, move toward the center to cross the pink trap, then continue north to the red destructible stone. Confirm the Druid’s blue shot leaves it intact. Use the Witch’s red fireball to clear it and reach the checkpoint. Check that the stone tiles disappear while the ground and neighboring decorations remain visible. The trap activates once, rotates both players' movement controls by 180 degrees, runs movement at 0.35x for 0.6 real seconds, and emits the expanding cream ring. Press F6 to reset the level and confirm the stone tiles return and cross the trap again.

For progression, take both players to the goal in `level-001.tmx`; the game loads `level-002.tmx` at its authored starts. Repeat through `level-003.tmx` and `level-004.tmx`; the final goal has no destination and shows the victory menu. At each goal, enter with only one player and confirm no transition occurs. If one player leaves before the second arrives, the goal should remain inactive. Multiple goals may each name a different sibling destination; if goal areas overlap, the lowest Tiled object ID wins deterministically.

In development builds, F1 requests the registered `invert_controls` feature, F2 requests `swap_abilities`, and F3 toggles collider outlines for world bounds, solids, traversal areas, barriers, player bodies, and the goal. The feature keys use the regular feature transaction. Press F6 during play or pause to reload only the current level. It reloads the authored starting positions and ability preset, restores barriers, traps, checkpoints, mana, movement mappings, and camera, and preserves joined device bindings. Keep a movement or action control held during reset and confirm it stays gated until all controls are released. Repeat the reset three times after changing gameplay state; entity counts should remain stable and no consumed trigger or destroyed barrier should persist.

## Leaderboard storage and verification

[RunTimer](src/level_timer.rs) records whether the run started at `levels/level-001.tmx` when the lobby enters loading. Retries and level changes preserve that decision. [Goal evaluation](src/goal.rs) enters `GameState::Complete` when both players overlap a goal without a `destination`. The [level loader](src/world/lifecycle.rs) resets the next start to Level 1 immediately and keeps the final map visible until the players leave the menu.

[Leaderboard logic](src/leaderboard.rs) loads the saved times before the [victory menu](src/ui/victory.rs) opens. [Victory input](src/input/victory.rs) edits the highlighted entry in memory and requests a write only on submission. Leaving the menu removes the temporary `Victory` resource.

| Target | Local storage |
| --- | --- |
| Desktop | `feature-maze/scores-v1.txt` under the first available root in this order — `LOCALAPPDATA`, `XDG_DATA_HOME`, `~/.local/share` |
| Browser | `localStorage` key `feature-maze.scores.v1` for the current origin, accessed through the WASM-only `web-sys` dependency |

Both targets use the header `feature-maze-v1` followed by one line per score, with whole seconds and the team name separated by a tab. A missing or empty store starts an empty board.

- **Saving disabled** means the game could not read the store or validate every entry. Check storage access and back up the original data before attempting repairs. The game leaves it untouched.
- **Could not save locally** leaves the entry editable. Check write access, close competing instances and try saving again. Desktop saves take a nonblocking lock and replace the score file via a temporary file.
- **Scores changed elsewhere** means the stored data changed since the menu opened. The game refuses the stale write. It reloads scores at the next victory. In a browser, avoid simultaneous saves in different tabs because the check and write are separate operations.

### Verify the victory menu

Run `nix develop -c cargo test --workspace --locked` for automated checks. The [ranking test](src/leaderboard.rs) submits Fox (75 s), Oak (70 s), Fox (70 s) and Bee (80 s) in that order. Expect Oak first, both Fox times next and Bee in fourth.

1. Run `nix develop -c cargo run`, press **3** then **Space**, and finish all four levels. Type `R L`, check the 20-character limit and save once. Confirm the editor disappears.
2. Relaunch with `nix develop -c just level 4`, press **3** then **Space**, and finish together. Check for **Unranked**, the saved time if it placed in the top three, and no name field.
3. Choose **Play Again** and check that Level 1 starts with the same players and a fresh TOTAL. On another finish, choose **Return to Lobby** and check that the victory menu disappears. Inspect the menu at 16:9, 4:3 and ultrawide.

## Input (bevy_enhanced_input)

Device input is read with [`bevy_enhanced_input`](https://docs.rs/bevy_enhanced_input) 0.27 (the release for Bevy 0.20). Code lives in `src/input/devices.rs`; nothing else reads keys or gamepad buttons for player controls. Each character has one context entity whose actions (`MoveAxes`, `MoveDpad`, `CastButton`) are rebuilt when the lobby assigns, replaces, or removes its device: WASD + F, arrows + K, or a specific gamepad (`GamepadDevice::Single`) with left stick, D-pad and South. Each connected gamepad also gets a small join context so a South press is traced to that exact gamepad for lobby join and pause rejoin. Enhanced input mouse sources are disabled. Bevy UI pointer clicks send the same menu commands as keyboard and controller shortcuts. Menu commands (`src/input/menu.rs`) use one context reading the keyboard and any connected gamepad: lobby mode 1/2/3 or D-pad left/up/right, start and resume with Space or Start, pause with Escape or Start, quit while paused on desktop with Escape or Select. Re-selecting the active lobby mode keeps joined devices. Victory name entry reads keyboard text and gamepad edges in `src/input/victory.rs`. Development hotkeys live in `src/debug.rs` (F1–F6). When Bevy removes a `Gamepad` component, the input plugin clears its player slot in every game state. Play pauses if either slot is empty. The left stick uses the library's radial `DeadZone` (threshold `GameTuning::input_deadzone`) and rescales analog magnitude above it; keyboard and D-pad diagonals come out normalized, and a stick outside the deadzone wins over the D-pad.

Features act on the semantic output, so they behave the same on every device: movement mappings (rotate/invert) transform the player's movement action value, and any feature, level reset, pause or rebinding gates input until all of that device's controls are released and drops pending cast edges. `cargo test --workspace` covers this with simulated gamepad and keyboard events (`input::devices::tests`). Manual check with hardware: choose lobby mode 1 or 2, press South on the gamepad to join, move with stick and D-pad, cast with South, walk into the `invert_controls` trap and confirm the remap applies and input stays dead until you release the stick and South. Unplug the gamepad to confirm the pause overlay, then press South on a replacement to rejoin. Not yet verified on physical Xbox or other controllers.

## Credits and background music

Feature Maze was created by Dennis Eisermann and Robert Jeutter.

- Level 1 plays Forest Frolic Loop by Kevin MacLeod. The supplied CC0 source is `assets/Forest Frolic Loop.m4a` and the game uses the Vorbis copy at `assets/audio/forest_frolic_loop.ogg`. [Track](https://freepd.cn/music/track/forest-frolic-loop) · [Free Game Assets' CC0 music catalog](https://www.freegameassets.com/music)
- Level 2 plays Dirty shoes blues by Loyalty Freak Music under CC0 1.0. The game uses the Vorbis copy at `assets/audio/dirty_shoes_blues.ogg`. [Free Music Archive release](https://freemusicarchive.org/index.php/music/Loyalty_Freak_Music/INSTRUMENTAL_RB_BEATS_TO_SING_OR_RAP_ON) · [Wikimedia Commons audio](https://commons.wikimedia.org/wiki/File:Loyalty_Freak_Music_-_04_-_Dirty_shoes_blues.ogg)
- Level 3 plays Breath by HoliznaCC0 under CC0 1.0. The game uses the Vorbis copy at `assets/audio/breath.ogg`. [Free Music Archive track](https://freemusicarchive.org/music/holiznacc0/bassic/breath-1/)
- Level 4 plays Make Love by HoliznaCC0 under CC0 1.0. The game uses the Vorbis copy at `assets/audio/make_love.ogg`. [Free Music Archive track](https://freemusicarchive.org/music/holiznacc0/bassic/make-love/)

Music loops during play and pauses during menus, loading, and pause. When play resumes, an unchanged path keeps its playback position. A different path starts a one-second equal-power crossfade, and a level with no `music` fades the outgoing track to silence. Fades advance in real time during play, so feature slow motion leaves their duration unchanged.

For a sound check, run `nix develop -c cargo run` and listen for Dirty shoes blues during level 2, the crossfade to Breath on entry to level 3, and the crossfade to Make Love on entry to level 4. Pause with Escape and resume with Space to check that playback picks up where it stopped. To test a fade to silence, link a disposable fixture with music to one without a `music` property, launch it with `nix develop -c env FEATURE_LABYRINTH_LEVEL=fixtures/your-music-test.tmx cargo run`, and walk both players into the goal. Pause during a fade and resume to check that it picks up where it stopped. Listen through a full loop to check looping.

### Gameplay sound effects

Short cues help both players hear when a spell fires, a barrier reacts, controls change or the pair reaches a goal. The [Freesound credits](assets/audio/sfx/CREDITS.md) list all eight CC0 sources and edits. Ship the entire `assets/audio/sfx/` directory with the game. Effects play locally and independently of the level music. An unavailable clip or audio device does not hold up play.

Run `nix develop -c cargo run`, press **3**, then **Space**. Check the following with the music playing.

- Cast with **F** and **K** separately and together. Listen for two distinct spells. Holding a key or trying again during cooldown should produce no extra sound.
- Shoot a red stone with blue for a ping, then red for a single shatter. Walk north from the Witch start to hear the trap power down once. Cross it again and listen for silence from that trap.
- Pause mid-cast with **Escape**. Resume with **Space** and restart with **R**. Old effects should stop without replaying. Finish together and check that one short jingle continues through the level change. Restart and timeout should never play it.
- Run `nix develop -c just level 2` and approach the exchange checkpoint. Listen for one chime and check that the cast sounds follow the swapped abilities. Check that you can still hear each other during simultaneous casts and while the music crossfades.

## Ability resources

Each spawned player has an independent `AbilityResources` component, initialized to the configured mana maximum. A successful cast spends 10 percentage points and starts a 0.5-second cooldown; pools regenerate at 3 points per gameplay second, capped at 100. Rejected casts leave both values unchanged. Timers advance from virtual gameplay time, so pause freezes them and slow motion scales them. Ability slots and resources remain separate on the same player entity, so exchanging slots does not move or reset mana/cooldown. Interactions do not spend mana. The bottom-corner player HUDs show current ability names/colors, mana, movement outputs for all four directions, and the Cast button.

For a HUD check, join with two gamepads, mixed gamepad/keyboard, and two-keyboard mode. Check the Witch panel at bottom left and the Druid panel at bottom right. Walk into a corner and confirm the panel moves clear of the character and returns when they leave. Check the names, spell colors and mana values. Trigger a movement mapping feature and confirm the arrows update immediately and the CAST keycap shows the correct button. Resize the window through 16:9, 4:3, and ultrawide aspect ratios; panels should remain inside the active 16:9 view. `cargo test --workspace` covers the keycaps and arrow directions for keyboard and gamepad bindings.

Projectiles use the character's active ability and last facing, starting north before any movement. Defaults are 8 tiles per second, 12 tiles of range, and 1.5 gameplay seconds of lifetime. To check this slice manually, join and cast with F (Witch) or K (Druid) before moving, then move in another direction and cast again; projectiles should follow north and then the latest facing. Hold the cast button and confirm it creates only one projectile per press. G, L and the gamepad East button no longer do anything. Fire at an ordinary wall and confirm the projectile stops at contact. Stand the partner in the shot path and confirm the shot passes through without moving or affecting them. For a barrier check, temporarily change `LevelLifecycleConfig::default` so `definition_path` is `assets/fixtures/level-schema.tmx` and `asset_path` is `fixtures/level-schema.tmx`, then run `nix develop -c cargo run`. Hit the red barrier with the blue shot and confirm it remains while the shot reflects once; then hit it with the red shot and confirm it disappears. Restore the default level paths after the check. `cargo test --workspace` covers matching, mismatched, reflection, bounds and simultaneous hits.

For a trap check, use those same temporary level paths and run `nix develop -c cargo run`. Walk either player across the visible purple trap near the Witch spawn; both movement mappings should rotate 180 degrees once and movement should run at 0.35 speed for 0.6 real seconds. Pause during that interval and confirm movement stops completely; after resuming, slow motion remains only if the real-time window has not expired. Leave and cross the trap again; it should not activate again. Restore the default level paths after the check. `cargo test --workspace` covers either player, simultaneous entry, high-speed crossing, re-entry and unsuccessful activation.

For a checkpoint check, use those same temporary level paths and run `nix develop -c cargo run`. Walk onto checkpoint 6 and confirm it activates as soon as you are within one tile: the ability slots should exchange and it becomes the current checkpoint. Stay next to it and confirm nothing repeats. Continue to checkpoint 12 and confirm its movement feature activates on approach, then return to checkpoint 6 and confirm it cannot become current again. Restore the default level paths after the check. `cargo test --workspace` covers entry-triggered activation, range, simultaneous entries, transaction failure and one-time activation.

For a feature ring check, use those same temporary level paths and activate the trap or either checkpoint. The cream colored ring should expand from the trigger across the shared view, reach the farthest screen corner, follow the trigger's position relative to the moving camera, and disappear within 0.6 real seconds. Repeat from checkpoint 12 to check an off-center origin. `cargo test --workspace` covers off-center reach, camera movement and bounded cleanup.

## Provisional tuning and open decisions

Use centralized defaults for speed (e.g. 4 tiles/s), tile size (32 world units), viewport (e.g. 32×18 tiles), margin (one tile), slow motion (0.35× for 0.6 real seconds), projectile speed/range/lifetime (8 tiles/s, 12 tiles, 1.5 gameplay seconds), interaction range (one tile), deadzone (0.2). These are implementation defaults, not user-approved balance values. Confirm Q28 reflection behavior, action keys, simultaneous trigger ordering, checkpoint fallback/restore details and target release platform before final release; none except dependency compatibility and a playable human map blocks core MVP work. Keep these decisions visible in Backlog.md.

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

## WASM browser release

The release target is a self-contained WebAssembly build for itch.io's HTML5 player. The Nix shell provides the WASM target, matching `wasm-bindgen` CLI, ZIP tools and Python validator. From the repository root:

```bash
nix develop
just release
```

This builds the game, packages its production maps and referenced assets, checks the archive, and writes `dist/itchio-release.zip` with `index.html` at the archive root. The build removes an older archive first, so a failed run cannot leave a stale release looking successful. Asset credits and the copied Kenney CC0 license are included.

Preview the exact packaged ZIP over HTTP:

```bash
just release-preview
```

Open `http://127.0.0.1:8001` and stop the server with Ctrl-C. Opening `index.html` directly with `file://` is unsupported. You can also run either recipe without entering the shell first using `nix develop -c just release` or `nix develop -c just release-preview`.

Upload `dist/itchio-release.zip` to an itch.io project configured as an HTML game. The game canvas fills the embed viewport and keeps its 16:9 camera framing; use itch.io's fullscreen control. To check a release, try it under a nested URL and in an iframe, inspect the browser console and network panel, then play through each numbered production level with two keyboard players. The packaged WASM uses the same gameplay code and controls as the native build.

Release verification on 2026-12-13: the archive built and validated, then loaded in Chromium with WebGL enabled at the root URL, a nested URL and an iframe. Two-keyboard mode entered gameplay. Firefox was not installed, Safari was not verified, and a complete level playthrough and itch.io upload remain unverified.

`just release-native` builds the native release binary. `cargo run` remains the native development workflow.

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
