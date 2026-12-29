use bevy::{asset::RecursiveDependencyLoadState, ecs::system::SystemParam, prelude::*};
use bevy_ecs_tiled::prelude::{
    TilePos, TileStorage, TileVisible, TiledMap, TiledMapAsset, TiledName, TiledPostUpdateSystems,
    TiledTilemapOf, TilemapAnchor,
};
use std::path::Path;

use crate::{
    abilities::AbilityResources,
    doors::{
        BLUE_DOOR_IMAGE, BUTTON_PRESSED_IMAGE, BUTTON_UNPRESSED_IMAGE, RED_DOOR_IMAGE,
        RuntimeButton, RuntimeDoor,
    },
    features::{FeatureRegistry, OverlapTrigger},
    level_timer::LevelTimer,
    model::{
        AbilityKind, AbilityPreset, AbilitySlots, CharacterKind, GameTuning, LevelId, PlayerId,
        PlayerIdentity, StableObjectId,
    },
    player::{
        PLAYER_SPRITE_COLUMNS, PLAYER_SPRITE_SHEET_PATH, PlayerBody, PlayerFacing,
        PlayerMovementSegment, PlayerSpriteAnimation,
    },
    state::GameState,
};

use super::{
    DEFAULT_LEVEL_ASSET_PATH, DEFAULT_LEVEL_DEFINITION_PATH,
    level::{BarrierState, CollisionGeometry, FeatureId, LevelDefinition, LevelObject, WorldRect},
    terrain::{TerrainTextureArray, TerrainTextureAssets, TerrainTextureRegistry},
    terrain_blending::{TerrainBlendField, TerrainBlendMaterial, TerrainBlendNoiseConfig},
    terrain_rendering::{
        TERRAIN_BLEND_RENDER_Z, TERRAIN_RENDER_Z, build_ground_terrain_blend_mesh,
        build_ground_terrain_meshes,
    },
};

#[derive(Resource, Clone, Debug)]
pub struct LevelLifecycleConfig {
    pub definition_path: String,
    pub asset_path: String,
    pub feature_registry: FeatureRegistry,
}

impl Default for LevelLifecycleConfig {
    fn default() -> Self {
        Self {
            definition_path: DEFAULT_LEVEL_DEFINITION_PATH.into(),
            asset_path: DEFAULT_LEVEL_ASSET_PATH.into(),
            feature_registry: FeatureRegistry::default(),
        }
    }
}

impl LevelLifecycleConfig {
    /// Compares asset paths so an interior `./` in the Level 1 path preserves eligibility.
    pub(crate) fn is_first_level(&self) -> bool {
        Path::new(&self.asset_path) == Path::new(DEFAULT_LEVEL_ASSET_PATH)
    }

    pub(crate) fn reset_to_first_level(&mut self) {
        self.definition_path = DEFAULT_LEVEL_DEFINITION_PATH.into();
        self.asset_path = DEFAULT_LEVEL_ASSET_PATH.into();
    }

    pub(crate) fn select_destination(&mut self, destination: &str) {
        self.definition_path = Path::new(&self.definition_path)
            .parent()
            .unwrap_or(Path::new(""))
            .join(destination)
            .display()
            .to_string();
        self.asset_path = Path::new(&self.asset_path)
            .parent()
            .unwrap_or(Path::new(""))
            .join(destination)
            .display()
            .to_string();
    }
}

#[derive(Resource, Default)]
pub struct LevelLifecycle {
    pub status: LevelLoadStatus,
    pub error: Option<String>,
    pub(crate) terrain_blend_field: Option<TerrainBlendField>,
    definition: Option<LevelDefinition>,
    handle: Option<Handle<TiledMapAsset>>,
}

impl LevelLifecycle {
    /// Music path of the loaded level, relative to `assets/`; `None` means silence.
    pub fn music_path(&self) -> Option<&str> {
        self.definition.as_ref()?.music_path.as_deref()
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum LevelLoadStatus {
    #[default]
    Idle,
    WaitingForAssets,
    Ready,
    Failed,
}

#[derive(Component)]
pub struct LevelOwned;

#[derive(Component, Clone, Debug)]
pub struct AuthoredLevelObject(pub LevelObject);

#[derive(Component, Clone, Copy, Debug, Eq, PartialEq)]
pub struct PlayerSpawnId(pub StableObjectId);

pub struct LevelLifecyclePlugin;

impl Plugin for LevelLifecyclePlugin {
    /// Resets the next start on victory but keeps the final map behind the menu until exit.
    fn build(&self, app: &mut App) {
        app.init_resource::<LevelLifecycleConfig>()
            .init_resource::<LevelLifecycle>()
            .init_resource::<CollisionGeometry>()
            .init_resource::<LevelTimer>()
            .add_systems(OnEnter(GameState::Loading), begin_level_load)
            .add_systems(
                Update,
                finish_level_load.run_if(in_state(GameState::Loading)),
            )
            .add_systems(
                PostUpdate,
                hide_destroyed_decoration
                    .after(TiledPostUpdateSystems::SyncRender)
                    .run_if(in_state(GameState::Playing)),
            )
            .add_systems(
                OnTransition {
                    exited: GameState::Paused,
                    entered: GameState::Lobby,
                },
                (reset_config_to_first_level, unload_level),
            )
            .add_systems(OnEnter(GameState::Complete), reset_config_to_first_level)
            .add_systems(OnExit(GameState::Complete), unload_level);
    }
}

#[derive(SystemParam)]
struct LevelLoadParams<'w> {
    config: Res<'w, LevelLifecycleConfig>,
    tuning: Res<'w, GameTuning>,
    registry: Res<'w, TerrainTextureRegistry>,
    blend_noise: Res<'w, TerrainBlendNoiseConfig>,
    terrain_textures: ResMut<'w, TerrainTextureAssets>,
    terrain_texture_array: Res<'w, TerrainTextureArray>,
    meshes: ResMut<'w, Assets<Mesh>>,
    materials: ResMut<'w, Assets<ColorMaterial>>,
    blend_materials: ResMut<'w, Assets<TerrainBlendMaterial>>,
    images: ResMut<'w, Assets<Image>>,
    texture_atlases: ResMut<'w, Assets<TextureAtlasLayout>>,
    lifecycle: ResMut<'w, LevelLifecycle>,
    geometry: ResMut<'w, CollisionGeometry>,
    timer: ResMut<'w, LevelTimer>,
    next_state: ResMut<'w, NextState<GameState>>,
}

fn reset_config_to_first_level(mut config: ResMut<LevelLifecycleConfig>) {
    config.reset_to_first_level();
}

fn begin_level_load(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    config: Res<LevelLifecycleConfig>,
    mut lifecycle: ResMut<LevelLifecycle>,
    mut geometry: ResMut<CollisionGeometry>,
) {
    despawn_level_entities(&mut commands);
    lifecycle.error = None;
    lifecycle.terrain_blend_field = None;
    lifecycle.definition = None;
    *geometry = CollisionGeometry::default();
    let handle = asset_server.load(config.asset_path.clone());
    commands.spawn((
        LevelOwned,
        Name::new("Active Tiled level"),
        TiledMap(handle.clone()),
        TilemapAnchor::Center,
    ));
    lifecycle.handle = Some(handle);
    lifecycle.status = LevelLoadStatus::WaitingForAssets;
}

fn registry_keys(config: &LevelLifecycleConfig) -> (Vec<&str>, Vec<&str>) {
    (
        config.feature_registry.feature_ids().collect(),
        config.feature_registry.preset_ids().collect(),
    )
}

#[cfg(test)]
fn load_validated_level(config: &LevelLifecycleConfig) -> Result<LevelDefinition, String> {
    let (features, presets) = registry_keys(config);
    LevelDefinition::load_validated(&config.definition_path, &features, &presets)
}

fn validate_loaded_level(
    config: &LevelLifecycleConfig,
    map: &bevy_ecs_tiled::tiled::Map,
) -> Result<LevelDefinition, String> {
    let (features, presets) = registry_keys(config);
    let definition = LevelDefinition::from_tiled_map(map)?;
    definition.validate(&features, &presets)?;
    Ok(definition)
}

fn finish_level_load(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    map_assets: Res<Assets<TiledMapAsset>>,
    mut params: LevelLoadParams,
) {
    if params.lifecycle.status != LevelLoadStatus::WaitingForAssets {
        return;
    }
    let Some(handle) = params.lifecycle.handle.as_ref() else {
        return;
    };
    match asset_server.recursive_dependency_load_state(handle) {
        RecursiveDependencyLoadState::Failed(error) => {
            let error = error.to_string();
            despawn_level_entities(&mut commands);
            fail_load(&mut params.lifecycle, &mut params.next_state, error);
        }
        RecursiveDependencyLoadState::Loaded => {
            if params.lifecycle.definition.is_none() {
                let Some(map_asset) = map_assets.get(handle) else {
                    return;
                };
                let definition = match validate_loaded_level(&params.config, &map_asset.map) {
                    Ok(definition) => definition,
                    Err(error) => {
                        despawn_level_entities(&mut commands);
                        fail_load(&mut params.lifecycle, &mut params.next_state, error);
                        return;
                    }
                };
                params.lifecycle.definition = Some(definition);
            }
            let Some(definition) = params.lifecycle.definition.as_ref() else {
                return;
            };
            if !definition.ground_terrain.is_empty() {
                params
                    .terrain_textures
                    .load_for_level(definition, &asset_server, &params.registry);
                if !params.terrain_texture_array.is_resolved() {
                    return;
                }
            }
            let blend_field =
                TerrainBlendField::from_level(definition, &params.registry, *params.blend_noise);
            *params.geometry = definition.collision_geometry();
            params.timer.start(definition.time_limit_seconds);
            spawn_level_objects(
                &mut commands,
                definition,
                &params.config,
                &params.tuning,
                &asset_server,
                &mut params.texture_atlases,
            );
            for (terrain, mesh) in build_ground_terrain_meshes(
                &definition.ground_terrain,
                definition.size_tiles,
                definition.tile_size_pixels,
                &params.registry,
            ) {
                let Some(texture) = params.terrain_textures.handle(terrain) else {
                    continue;
                };
                commands.spawn((
                    LevelOwned,
                    Name::new(format!("Ground terrain {}", terrain.as_str())),
                    Mesh2d(params.meshes.add(mesh)),
                    MeshMaterial2d(params.materials.add(ColorMaterial {
                        texture: Some(texture.clone()),
                        ..default()
                    })),
                    Transform::from_xyz(0.0, 0.0, TERRAIN_RENDER_Z),
                ));
            }
            if let Some(texture_array) = params.terrain_texture_array.handle() {
                match blend_field.to_weight_image() {
                    Ok(weight_image) => {
                        let weight_handle = params.images.add(weight_image);
                        let material = params.blend_materials.add(TerrainBlendMaterial::new(
                            texture_array.clone(),
                            weight_handle,
                            definition.size_tiles,
                            definition.tile_size_pixels,
                            &params.registry,
                            *params.blend_noise,
                            blend_field.noise_seed(),
                        ));
                        commands.spawn((
                            LevelOwned,
                            Name::new("Ground terrain blend overlay"),
                            Mesh2d(params.meshes.add(build_ground_terrain_blend_mesh(
                                definition.size_tiles,
                                definition.tile_size_pixels,
                            ))),
                            MeshMaterial2d(material),
                            Transform::from_xyz(0.0, 0.0, TERRAIN_BLEND_RENDER_Z),
                        ));
                    }
                    Err(error) => warn!("Terrain blending unavailable for this level: {error}"),
                }
            }
            params.lifecycle.terrain_blend_field = Some(blend_field);
            params.lifecycle.status = LevelLoadStatus::Ready;
            GameState::Loading.request_transition(GameState::Playing, &mut params.next_state);
        }
        _ => {}
    }
}

fn hide_destroyed_decoration(
    lifecycle: Res<LevelLifecycle>,
    geometry: Res<CollisionGeometry>,
    layers: Query<&TiledName>,
    tilemaps: Query<(&TiledTilemapOf, Ref<TileStorage>)>,
    mut tiles: Query<&mut TileVisible>,
) {
    let (Some(level), Some(map_bounds)) = (&lifecycle.definition, geometry.bounds) else {
        return;
    };
    for (layer, storage) in &tilemaps {
        if !(geometry.is_changed() || storage.is_changed())
            || !layers.get(layer.0).is_ok_and(|name| name.0 == "Decoration")
        {
            continue;
        }
        for object in &level.objects {
            let LevelObject::Destructible { id, bounds, .. } = object else {
                continue;
            };
            if geometry.barriers.iter().any(|barrier| barrier.id == *id) {
                continue;
            }
            // TilePos and gameplay bounds both start at the bottom of the map.
            let cell = level.tile_size_pixels.as_vec2();
            let min = ((bounds.min - map_bounds.min) / cell).as_uvec2();
            let end = ((bounds.max - map_bounds.min) / cell).as_uvec2();
            for y in min.y..end.y {
                for x in min.x..end.x {
                    if let Some(tile) = storage.checked_get(&TilePos::new(x, y))
                        && let Ok(mut visible) = tiles.get_mut(tile)
                    {
                        visible.0 = false;
                    }
                }
            }
        }
    }
}

fn fail_load(lifecycle: &mut LevelLifecycle, next_state: &mut NextState<GameState>, error: String) {
    error!("Level load failed: {error}");
    lifecycle.status = LevelLoadStatus::Failed;
    lifecycle.error = Some(error);
    lifecycle.terrain_blend_field = None;
    lifecycle.definition = None;
    lifecycle.handle = None;
    next_state.set(GameState::Lobby);
}

fn spawn_level_objects(
    commands: &mut Commands,
    definition: &LevelDefinition,
    config: &LevelLifecycleConfig,
    tuning: &GameTuning,
    asset_server: &AssetServer,
    texture_atlases: &mut Assets<TextureAtlasLayout>,
) {
    let ability_preset = config
        .feature_registry
        .ability_preset(&definition.initial_preset)
        .expect("level validation ensures its ability preset is registered");
    let images = LevelObjectImages {
        red_door: asset_server.load(RED_DOOR_IMAGE),
        blue_door: asset_server.load(BLUE_DOOR_IMAGE),
        button_unpressed: asset_server.load(BUTTON_UNPRESSED_IMAGE),
        button_pressed: asset_server.load(BUTTON_PRESSED_IMAGE),
    };
    let player_sprite_sheet = asset_server.load(PLAYER_SPRITE_SHEET_PATH);
    let player_sprite_layout = texture_atlases.add(TextureAtlasLayout::from_grid(
        UVec2::splat(tuning.tile_size_world_units as u32),
        PLAYER_SPRITE_COLUMNS,
        2,
        None,
        None,
    ));
    let context = LevelObjectSpawnContext {
        level_id: definition.id,
        ability_preset,
        tuning,
        images,
        player_sprites: PlayerSpriteAssets {
            sheet: player_sprite_sheet,
            layout: player_sprite_layout,
            tile_size: tuning.tile_size_world_units,
        },
    };
    for object in &definition.objects {
        context.spawn(commands, object);
    }
}

struct LevelObjectImages {
    red_door: Handle<Image>,
    blue_door: Handle<Image>,
    button_unpressed: Handle<Image>,
    button_pressed: Handle<Image>,
}

struct LevelObjectSpawnContext<'a> {
    level_id: LevelId,
    ability_preset: AbilityPreset,
    tuning: &'a GameTuning,
    images: LevelObjectImages,
    player_sprites: PlayerSpriteAssets,
}

impl LevelObjectSpawnContext<'_> {
    fn spawn(&self, commands: &mut Commands, object: &LevelObject) {
        match object {
            LevelObject::Spawn {
                id,
                character,
                position,
            } => spawn_player(
                commands,
                *id,
                *character,
                *position,
                self.ability_preset.slots_for(*character),
                AbilityResources::full(self.tuning),
                &self.player_sprites,
            ),
            LevelObject::Barrier { id, color, bounds } => {
                self.spawn_barrier(commands, object, *id, *color, *bounds);
            }
            LevelObject::Destructible { id, color, .. } => {
                self.spawn_destructible(commands, object, *id, *color);
            }
            LevelObject::OverlapTrigger {
                id,
                feature_id,
                bounds,
            } => self.spawn_overlap_trigger(commands, object, *id, feature_id.clone(), *bounds),
            LevelObject::Door { id, color, bounds } => {
                self.spawn_door(commands, object, *id, *color, *bounds);
            }
            LevelObject::Button {
                id,
                door_id,
                bounds,
            } => self.spawn_button(commands, object, *id, *door_id, *bounds),
            LevelObject::Solid { .. }
            | LevelObject::Traversal { .. }
            | LevelObject::Goal { .. } => self.spawn_authored_placeholder(commands, object),
        }
    }

    fn spawn_barrier(
        &self,
        commands: &mut Commands,
        object: &LevelObject,
        id: StableObjectId,
        color: AbilityKind,
        bounds: WorldRect,
    ) {
        let entity = spawn_barrier_state(commands, object, id, color, "barrier");
        commands.entity(entity).insert((
            Sprite::from_color(barrier_render_color(color), bounds.size()),
            bounds_transform(bounds),
        ));
    }

    fn spawn_destructible(
        &self,
        commands: &mut Commands,
        object: &LevelObject,
        id: StableObjectId,
        color: AbilityKind,
    ) {
        // The Decoration layer supplies the stone artwork, so a sprite would draw it twice.
        spawn_barrier_state(commands, object, id, color, "stone");
    }

    fn spawn_door(
        &self,
        commands: &mut Commands,
        object: &LevelObject,
        id: StableObjectId,
        color: AbilityKind,
        bounds: WorldRect,
    ) {
        let color_name = ability_color_name(color);
        let image = match color {
            AbilityKind::RedFireball => self.images.red_door.clone(),
            AbilityKind::BlueFireball => self.images.blue_door.clone(),
        };
        commands.spawn((
            LevelOwned,
            Name::new(format!("{color_name} door {}", id.object())),
            AuthoredLevelObject(object.clone()),
            RuntimeDoor {
                id,
                bounds,
                is_open: false,
                closed_image: image.clone(),
            },
            Sprite::from_image(image),
            bounds_transform(bounds),
            Visibility::Visible,
        ));
    }

    fn spawn_button(
        &self,
        commands: &mut Commands,
        object: &LevelObject,
        id: StableObjectId,
        door_id: StableObjectId,
        bounds: WorldRect,
    ) {
        commands.spawn((
            LevelOwned,
            Name::new(format!("Door button {}", id.object())),
            AuthoredLevelObject(object.clone()),
            RuntimeButton {
                id,
                door_id,
                bounds,
                is_pressed: false,
                unpressed_image: self.images.button_unpressed.clone(),
                pressed_image: self.images.button_pressed.clone(),
            },
            Sprite::from_image(self.images.button_unpressed.clone()),
            bounds_transform(bounds),
        ));
    }

    fn spawn_overlap_trigger(
        &self,
        commands: &mut Commands,
        object: &LevelObject,
        id: StableObjectId,
        feature_id: FeatureId,
        bounds: WorldRect,
    ) {
        commands.spawn((
            LevelOwned,
            Name::new(format!("Feature overlap trigger {}", id.object())),
            AuthoredLevelObject(object.clone()),
            OverlapTrigger {
                id,
                feature_id,
                bounds,
                activated: false,
            },
        ));
    }

    fn spawn_authored_placeholder(&self, commands: &mut Commands, object: &LevelObject) {
        let id = object.id().object();
        commands.spawn((
            LevelOwned,
            Name::new(format!("Level {} object {}", self.level_id.get(), id)),
            AuthoredLevelObject(object.clone()),
        ));
    }
}

fn ability_color_name(color: AbilityKind) -> &'static str {
    match color {
        AbilityKind::RedFireball => "Red",
        AbilityKind::BlueFireball => "Blue",
    }
}

fn barrier_render_color(color: AbilityKind) -> Color {
    match color {
        AbilityKind::RedFireball => Color::srgb(0.82, 0.16, 0.14),
        AbilityKind::BlueFireball => Color::srgb(0.18, 0.35, 0.86),
    }
}

fn bounds_transform(bounds: WorldRect) -> Transform {
    Transform::from_translation(bounds.center().extend(1.0))
}

fn spawn_barrier_state(
    commands: &mut Commands,
    object: &LevelObject,
    id: StableObjectId,
    color: AbilityKind,
    kind: &str,
) -> Entity {
    let color_name = ability_color_name(color);
    commands
        .spawn((
            LevelOwned,
            Name::new(format!("{color_name} {kind} {}", id.object())),
            AuthoredLevelObject(object.clone()),
            BarrierState { id, color },
        ))
        .id()
}

struct PlayerSpriteAssets {
    sheet: Handle<Image>,
    layout: Handle<TextureAtlasLayout>,
    tile_size: f32,
}

fn spawn_player(
    commands: &mut Commands,
    spawn_id: StableObjectId,
    character: CharacterKind,
    position: Vec2,
    abilities: AbilitySlots,
    resources: AbilityResources,
    sprite_assets: &PlayerSpriteAssets,
) {
    let (player, name, atlas_index) = match character {
        CharacterKind::Witch => (PlayerId::One, "Witch", 0),
        CharacterKind::Druid => (PlayerId::Two, "Druid", PLAYER_SPRITE_COLUMNS as usize),
    };
    let mut sprite = Sprite::from_atlas_image(
        sprite_assets.sheet.clone(),
        TextureAtlas {
            layout: sprite_assets.layout.clone(),
            index: atlas_index,
        },
    );
    sprite.custom_size = Some(Vec2::splat(sprite_assets.tile_size));
    commands.spawn((
        LevelOwned,
        Name::new(name),
        PlayerIdentity::for_player(player),
        abilities,
        resources,
        PlayerFacing::default(),
        PlayerMovementSegment {
            start: position,
            end: position,
        },
        PlayerSpawnId(spawn_id),
        PlayerBody {
            half_extents: Vec2::splat(sprite_assets.tile_size / 2.0),
        },
        PlayerSpriteAnimation::default(),
        sprite,
        Transform::from_translation(position.extend(2.0)),
    ));
}

fn despawn_level_entities(commands: &mut Commands) {
    commands.queue(|world: &mut World| {
        let entities: Vec<_> = world
            .query_filtered::<Entity, With<LevelOwned>>()
            .iter(world)
            .collect();
        for entity in entities {
            world.despawn(entity);
        }
    });
}

fn unload_level(
    mut commands: Commands,
    mut lifecycle: ResMut<LevelLifecycle>,
    mut geometry: ResMut<CollisionGeometry>,
) {
    despawn_level_entities(&mut commands);
    lifecycle.status = LevelLoadStatus::Idle;
    *geometry = CollisionGeometry::default();
    lifecycle.error = None;
    lifecycle.terrain_blend_field = None;
    lifecycle.definition = None;
    lifecycle.handle = None;
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::time::Duration;

    use bevy::{
        app::AppExit,
        ecs::system::{RunSystemOnce, SystemParam},
        input::mouse::MouseScrollPixelsPerLine,
        prelude::*,
        state::app::StatesPlugin,
        time::{Real, Virtual},
    };
    use bevy_ecs_tiled::tiled::Loader;

    use super::{
        AuthoredLevelObject, DEFAULT_LEVEL_ASSET_PATH, DEFAULT_LEVEL_DEFINITION_PATH,
        LevelLifecycle, LevelLifecycleConfig, LevelLoadStatus, LevelOwned, PLAYER_SPRITE_COLUMNS,
        PlayerFacing, PlayerIdentity, PlayerSpawnId, despawn_level_entities, fail_load,
        load_validated_level, reset_config_to_first_level, spawn_level_objects, unload_level,
        validate_loaded_level,
    };
    use crate::{
        abilities::{AbilityPlugin, AbilityResources, Projectile},
        debug::DebugPlugin,
        doors::{DoorsPlugin, RuntimeButton, RuntimeDoor},
        features::{FeaturePlugin, OverlapTrigger},
        goal::GoalPlugin,
        input::{
            ActionEdge, InputGate, InputMappings, LobbyAssignments, LobbyMode, LobbyPlugin,
            MovementTransform, SemanticAction, SemanticActionBuffer,
        },
        level_timer::{LevelTimer, LevelTimerPlugin},
        model::{
            AbilityKind, AbilitySlot, AbilitySlots, CharacterKind, GameTuning, LevelId, PlayerId,
            StableObjectId,
        },
        player::{PlayerBody, PlayerMovementSegment},
        slow_motion::SlowMotionPlugin,
        state::{GameFlowPlugin, GameState},
        ui::{HudPlugin, movement_labels},
        world::{
            level::{
                BarrierState, CollisionGeometry, LevelDefinition, LevelObject, PresetId, WorldRect,
            },
            terrain::TerrainTextureRegistry,
            terrain_blending::{TerrainBlendField, TerrainBlendMaterial, TerrainBlendNoiseConfig},
            terrain_rendering::{TERRAIN_BLEND_RENDER_Z, TERRAIN_RENDER_Z},
        },
    };

    #[test]
    fn music_selection_follows_the_loaded_level() {
        use bevy::{
            asset::AssetPlugin,
            audio::{AudioLoader, AudioPlayer, AudioSource, GlobalVolume},
            time::TimeUpdateStrategy,
        };

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default(), StatesPlugin))
            .init_state::<GameState>()
            .init_resource::<LevelLifecycle>()
            .init_resource::<GlobalVolume>()
            .init_asset::<AudioSource>()
            .init_asset_loader::<AudioLoader>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs(1)))
            .add_plugins(crate::audio::GameplayMusicPlugin);

        let mut switch_level = |path| {
            let definition = LevelDefinition::load(path).unwrap();
            app.world_mut()
                .resource_mut::<NextState<GameState>>()
                .set(GameState::Loading);
            app.update();
            app.world_mut().resource_mut::<LevelLifecycle>().definition = Some(definition);
            app.world_mut()
                .resource_mut::<NextState<GameState>>()
                .set(GameState::Playing);
            app.update();
            let world = app.world_mut();
            world
                .query_filtered::<Entity, With<AudioPlayer>>()
                .iter(world)
                .collect::<Vec<_>>()
        };

        assert!(switch_level("assets/fixtures/level-schema.tmx").is_empty());
        let first = switch_level("assets/fixtures/doors.tmx");
        assert_eq!(first.len(), 1);
        assert_eq!(switch_level("assets/levels/level-001.tmx"), first);
        assert!(
            switch_level("assets/levels/level-002.tmx")
                .iter()
                .any(|entity| !first.contains(entity))
        );
        assert!(switch_level("assets/fixtures/level-schema.tmx").is_empty());
    }

    #[test]
    fn destruction_hides_only_the_stones_decoration_tiles() {
        use bevy_ecs_tiled::prelude::{
            TilePos, TileStorage, TileVisible, TiledName, TiledTilemapOf, TilemapSize,
        };
        use bevy_ecs_tiled::tiled::Loader;

        let config = LevelLifecycleConfig::default();
        let definition = load_validated_level(&config).unwrap();
        let map = Loader::new().load_tmx_map(config.definition_path).unwrap();
        let mut app = App::new();
        app.insert_resource(definition.collision_geometry())
            .insert_resource(LevelLifecycle {
                definition: Some(definition),
                ..default()
            })
            .add_systems(PostUpdate, super::hide_destroyed_decoration);

        let mut expected = Vec::new();
        for layer in map.layers() {
            let Some(tile_layer) = layer.as_tile_layer() else {
                continue;
            };
            let entity = app.world_mut().spawn(TiledName(layer.name.clone())).id();
            let mut storage = TileStorage::empty(TilemapSize::new(map.width, map.height));
            for y in 32..=35 {
                for x in 13..=16 {
                    if tile_layer.get_tile(x, y).is_some() {
                        let tile = app.world_mut().spawn(TileVisible(true)).id();
                        storage.set(&TilePos::new(x as u32, map.height - 1 - y as u32), tile);
                        let covered = layer.name == "Decoration" && (x, y) == (14, 34);
                        expected.push((tile, covered));
                    }
                }
            }
            app.world_mut().spawn((TiledTilemapOf(entity), storage));
        }
        assert_eq!(expected.iter().filter(|(_, covered)| *covered).count(), 1);
        app.update();
        assert!(
            expected
                .iter()
                .all(|(tile, _)| app.world().get::<TileVisible>(*tile).unwrap().0)
        );

        app.world_mut()
            .resource_mut::<CollisionGeometry>()
            .barriers
            .retain(|barrier| barrier.id.object() != 42);
        app.update();
        for (tile, covered) in expected {
            assert_eq!(app.world().get::<TileVisible>(tile).unwrap().0, !covered);
        }
    }

    #[derive(Resource)]
    struct FixtureDefinition(LevelDefinition);

    #[derive(SystemParam)]
    struct FixtureSpawnParams<'w> {
        asset_server: Res<'w, AssetServer>,
        texture_atlases: ResMut<'w, Assets<TextureAtlasLayout>>,
        definition: Res<'w, FixtureDefinition>,
        config: Res<'w, LevelLifecycleConfig>,
        tuning: Res<'w, GameTuning>,
        geometry: ResMut<'w, CollisionGeometry>,
    }

    fn spawn_disposable_fixture(mut commands: Commands, mut params: FixtureSpawnParams) {
        despawn_level_entities(&mut commands);
        *params.geometry = params.definition.0.collision_geometry();
        spawn_level_objects(
            &mut commands,
            &params.definition.0,
            &params.config,
            &params.tuning,
            &params.asset_server,
            &mut params.texture_atlases,
        );
    }

    fn fixture_player_entity(app: &mut App, player: PlayerId) -> Entity {
        let world = app.world_mut();
        let mut players = world.query_filtered::<(Entity, &PlayerIdentity), With<LevelOwned>>();
        players
            .iter(world)
            .find_map(|(entity, identity)| (identity.player_id() == player).then_some(entity))
            .expect("fixture should spawn both players")
    }

    fn set_fixture_player_position(app: &mut App, player: PlayerId, position: Vec2) {
        let entity = fixture_player_entity(app, player);
        app.world_mut()
            .get_mut::<Transform>(entity)
            .expect("fixture player should have a transform")
            .translation = position.extend(2.0);
    }

    fn set_frame_delta(app: &mut App, delta: Duration) {
        app.world_mut()
            .resource_mut::<Time<Virtual>>()
            .advance_by(delta);
        app.update();
    }

    /// Checks for exact text matches anywhere in the fixture, independent of entity order.
    fn assert_hud_contains(app: &mut App, expected: &[&str]) {
        let world = app.world_mut();
        let mut texts = world.query::<&Text>();
        for value in expected {
            assert!(
                texts.iter(world).any(|text| text.0 == *value),
                "missing HUD text {value}"
            );
        }
    }

    fn reset_from_debug_key(app: &mut App) {
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::F6);
        app.update();
        app.update();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .reset(KeyCode::F6);
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Playing);
        for _ in 0..3 {
            if *app.world().resource::<State<GameState>>().get() == GameState::Playing {
                break;
            }
            app.update();
        }
        assert_eq!(
            *app.world().resource::<State<GameState>>().get(),
            GameState::Playing
        );
    }

    /// Starts a headless level in play with both keyboard slots ready and time controlled by the test.
    fn m2_fixture_test_app(config: LevelLifecycleConfig) -> (App, LevelDefinition) {
        let definition = load_validated_level(&config).expect("M2 fixture should validate");
        let mut app = App::new();
        app.add_plugins((TaskPoolPlugin::default(), StatesPlugin))
            .add_plugins(GameFlowPlugin)
            .add_plugins(AssetPlugin::default())
            .add_plugins(ImagePlugin::default_nearest())
            .add_plugins(bevy::image::TextureAtlasPlugin)
            .insert_resource(GameTuning::default())
            .insert_resource(config)
            .insert_resource(FixtureDefinition(definition.clone()))
            .insert_resource(Time::<Real>::default())
            .insert_resource(Time::<Virtual>::default())
            .init_resource::<Time>()
            .insert_resource(CollisionGeometry::default())
            .init_resource::<LevelLifecycle>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<MouseScrollPixelsPerLine>()
            .add_message::<AppExit>()
            .init_resource::<crate::leaderboard::Victory>()
            .add_plugins(LobbyPlugin)
            .add_plugins(AbilityPlugin)
            .add_plugins(FeaturePlugin)
            .add_plugins(DoorsPlugin)
            .add_plugins(SlowMotionPlugin)
            .add_plugins(LevelTimerPlugin)
            .add_plugins(GoalPlugin)
            .add_plugins(HudPlugin)
            .add_plugins(DebugPlugin)
            .add_systems(OnEnter(GameState::Loading), spawn_disposable_fixture)
            .add_systems(OnExit(GameState::Complete), unload_level);
        app.finish();
        app.cleanup();
        app.update();
        app.world_mut()
            .resource_mut::<LobbyAssignments>()
            .select_mode(LobbyMode::TwoKeyboards);
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Loading);
        app.update();
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Playing);
        for _ in 0..3 {
            if *app.world().resource::<State<GameState>>().get() == GameState::Playing {
                break;
            }
            app.update();
        }
        assert_eq!(
            *app.world().resource::<State<GameState>>().get(),
            GameState::Playing
        );
        (app, definition)
    }

    #[derive(Resource)]
    struct TestCycle {
        step: u8,
        definition: LevelDefinition,
        config: LevelLifecycleConfig,
        tuning: GameTuning,
    }

    fn run_test_cycle(
        mut commands: Commands,
        asset_server: Res<AssetServer>,
        mut texture_atlases: ResMut<Assets<TextureAtlasLayout>>,
        mut cycle: ResMut<TestCycle>,
    ) {
        match cycle.step {
            0 | 2 | 4 => {
                spawn_level_objects(
                    &mut commands,
                    &cycle.definition,
                    &cycle.config,
                    &cycle.tuning,
                    &asset_server,
                    &mut texture_atlases,
                );
                spawn_fixture_terrain_rendering(&mut commands, &cycle.definition);
                cycle.step += 1;
            }
            1 | 3 => {
                despawn_level_entities(&mut commands);
                cycle.step += 1;
            }
            _ => {}
        }
    }

    fn spawn_fixture_terrain_rendering(commands: &mut Commands, definition: &LevelDefinition) {
        let terrains: BTreeSet<_> = definition
            .ground_terrain
            .iter()
            .map(|terrain| terrain.id)
            .collect();
        for terrain in terrains {
            commands.spawn((
                LevelOwned,
                Name::new(format!("Ground terrain {}", terrain.as_str())),
                Mesh2d(Handle::default()),
                MeshMaterial2d::<ColorMaterial>(Handle::default()),
                Transform::from_xyz(0.0, 0.0, TERRAIN_RENDER_Z),
                Visibility::Visible,
            ));
        }
        if !definition.ground_terrain.is_empty() {
            commands.spawn((
                LevelOwned,
                Name::new("Ground terrain blend overlay"),
                Mesh2d(Handle::default()),
                MeshMaterial2d::<TerrainBlendMaterial>(Handle::default()),
                Transform::from_xyz(0.0, 0.0, TERRAIN_BLEND_RENDER_Z),
                Visibility::Visible,
            ));
        }
    }

    #[test]
    fn pause_freezes_the_request_frame_even_at_the_goal_and_timer_deadline() {
        let (mut app, definition) = m2_fixture_test_app(LevelLifecycleConfig::default());
        let goal = definition
            .objects
            .iter()
            .find_map(|object| match object {
                LevelObject::Goal { bounds, .. } => Some((bounds.min + bounds.max) / 2.),
                _ => None,
            })
            .unwrap();
        for player in PlayerId::ALL {
            set_fixture_player_position(&mut app, player, goal);
        }
        let witch = fixture_player_entity(&mut app, PlayerId::One);
        let world = app.world_mut();
        world
            .get_mut::<AbilityResources>(witch)
            .unwrap()
            .mana_percent = 50.;
        world.resource_mut::<LevelTimer>().start(Some(1));
        world
            .resource_mut::<Time<Real>>()
            .advance_by(Duration::from_secs(1));
        let mut keys = world.resource_mut::<ButtonInput<KeyCode>>();
        for key in [KeyCode::Escape, KeyCode::F6, KeyCode::KeyW, KeyCode::KeyF] {
            keys.press(key);
        }
        set_frame_delta(&mut app, Duration::from_secs(1));

        let world = app.world_mut();
        assert!(matches!(
            world.resource::<NextState<GameState>>(),
            NextState::Pending(GameState::Paused)
        ));
        assert_eq!(world.resource::<LevelTimer>().remaining_seconds(), Some(1.));
        assert_eq!(
            world.resource::<LevelLifecycleConfig>().asset_path,
            DEFAULT_LEVEL_ASSET_PATH
        );
        assert_eq!(
            world.get::<AbilityResources>(witch).unwrap().mana_percent,
            50.
        );
        assert_eq!(world.query::<&Projectile>().iter(world).count(), 0);
        assert_eq!(
            world
                .resource::<crate::input::RawMovementIntent>()
                .get(PlayerId::One),
            Vec2::ZERO
        );
    }

    #[test]
    fn returning_from_pause_unloads_the_run_before_the_lobby_preview() {
        let mut app = App::new();
        app.add_plugins((StatesPlugin, GameFlowPlugin, super::LevelLifecyclePlugin));
        app.world_mut()
            .resource_mut::<LevelLifecycleConfig>()
            .select_destination("level-003.tmx");
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Paused);
        app.update();
        let player = app.world_mut().spawn(LevelOwned).id();
        app.world_mut().resource_mut::<LevelLifecycle>().status = LevelLoadStatus::Ready;
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Lobby);
        app.update();

        assert!(app.world().get_entity(player).is_err());
        assert_eq!(
            app.world().resource::<LevelLifecycle>().status,
            LevelLoadStatus::Idle
        );
        assert_eq!(
            app.world().resource::<LevelLifecycleConfig>().asset_path,
            DEFAULT_LEVEL_ASSET_PATH
        );
    }

    #[test]
    fn entering_complete_resets_the_lifecycle_to_the_first_level() {
        let mut app = App::new();
        app.add_plugins(StatesPlugin)
            .add_plugins(GameFlowPlugin)
            .insert_resource(LevelLifecycleConfig::default())
            .add_systems(OnEnter(GameState::Complete), reset_config_to_first_level);
        app.world_mut()
            .resource_mut::<LevelLifecycleConfig>()
            .select_destination("level-004.tmx");
        assert_eq!(
            app.world()
                .resource::<LevelLifecycleConfig>()
                .definition_path,
            "assets/levels/level-004.tmx"
        );

        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Complete);
        app.update();

        let config = app.world().resource::<LevelLifecycleConfig>();
        assert_eq!(config.definition_path, DEFAULT_LEVEL_DEFINITION_PATH);
        assert_eq!(config.asset_path, DEFAULT_LEVEL_ASSET_PATH);
    }

    #[test]
    fn loaded_tiled_map_definition_validates_for_browser_runtime() {
        let config = LevelLifecycleConfig::default();
        let map = Loader::new()
            .load_tmx_map(config.definition_path.as_str())
            .expect("the default Tiled map should load");
        let definition = validate_loaded_level(&config, &map)
            .expect("the Bevy-loaded map definition should validate");

        assert_eq!(definition.id.get(), 8);
        assert_eq!(definition.size_tiles, UVec2::new(32, 40));
    }

    #[test]
    fn default_gameplay_map_validates_with_obstacles_and_overlap_trigger() {
        let config = LevelLifecycleConfig::default();
        let definition =
            load_validated_level(&config).expect("the map the game starts must validate");

        assert_eq!(definition.size_tiles, UVec2::new(32, 40));
        assert!(
            config
                .feature_registry
                .ability_preset(&PresetId::new("alternate_colors"))
                .is_some()
        );
        assert_eq!(
            definition
                .objects
                .iter()
                .filter(|object| matches!(object, LevelObject::Solid { .. }))
                .count(),
            20
        );
        assert_eq!(
            definition
                .objects
                .iter()
                .filter(|object| matches!(object, LevelObject::Traversal { .. }))
                .count(),
            0
        );
        assert_eq!(
            definition
                .objects
                .iter()
                .filter(|object| matches!(object, LevelObject::OverlapTrigger { .. }))
                .count(),
            4
        );
    }

    #[test]
    fn door_fixture_spawns_closed_doors_and_unpressed_linked_buttons() {
        let config = LevelLifecycleConfig {
            definition_path: "assets/fixtures/doors.tmx".into(),
            asset_path: "fixtures/doors.tmx".into(),
            ..default()
        };
        let (mut app, _) = m2_fixture_test_app(config);
        let world = app.world_mut();
        let doors: Vec<_> = world
            .query::<(&RuntimeDoor, &Visibility)>()
            .iter(world)
            .map(|(door, visibility)| (door.is_open, *visibility))
            .collect();
        let buttons: Vec<_> = world
            .query::<&RuntimeButton>()
            .iter(world)
            .map(|button| button.is_pressed)
            .collect();

        assert_eq!(doors.len(), 2);
        assert!(
            doors
                .iter()
                .all(|(open, visibility)| { !open && *visibility == Visibility::Visible })
        );
        assert_eq!(buttons.len(), 4);
        assert!(buttons.iter().all(|pressed| !pressed));
        assert_eq!(app.world().resource::<CollisionGeometry>().doors.len(), 2);
    }

    #[test]
    fn players_spawn_on_the_correct_sprite_row_with_32_unit_collision_boxes() {
        let (mut app, _) = m2_fixture_test_app(LevelLifecycleConfig::default());
        let players: Vec<_> = {
            let world = app.world_mut();
            let mut query = world.query::<(&PlayerIdentity, &PlayerBody, &Sprite)>();
            query
                .iter(world)
                .map(|(identity, body, sprite)| {
                    let atlas = sprite
                        .texture_atlas
                        .as_ref()
                        .expect("player sprite should use the shared atlas");
                    (
                        identity.character(),
                        body.half_extents,
                        sprite.custom_size,
                        atlas.index,
                        atlas.layout.clone(),
                    )
                })
                .collect()
        };

        assert_eq!(players.len(), 2);
        for (character, half_extents, custom_size, atlas_index, layout_handle) in players {
            assert_eq!(half_extents, Vec2::splat(16.0));
            assert_eq!(custom_size, Some(Vec2::splat(32.0)));
            assert_eq!(
                atlas_index,
                match character {
                    CharacterKind::Witch => 0,
                    CharacterKind::Druid => 4,
                }
            );
            let layout = app
                .world()
                .resource::<Assets<TextureAtlasLayout>>()
                .get(&layout_handle)
                .expect("player atlas layout should be registered");
            assert_eq!(layout.size, UVec2::new(128, 64));
            assert_eq!(layout.textures.len(), 8);
        }
    }

    #[test]
    fn default_example_overlap_trigger_spawns_and_activates_once() {
        let (mut app, definition) = m2_fixture_test_app(LevelLifecycleConfig::default());
        let (overlap_trigger_id, overlap_trigger_feature, overlap_trigger_bounds) = definition
            .objects
            .iter()
            .find_map(|object| match object {
                LevelObject::OverlapTrigger {
                    id,
                    feature_id,
                    bounds,
                } => Some((*id, feature_id.as_str(), *bounds)),
                _ => None,
            })
            .expect("default example should have an overlap trigger");
        assert_eq!(overlap_trigger_feature, "invert_controls");
        let tile_size = 32.0;
        for coordinate in [
            overlap_trigger_bounds.min.x,
            overlap_trigger_bounds.min.y,
            overlap_trigger_bounds.max.x,
            overlap_trigger_bounds.max.y,
        ] {
            assert_eq!(coordinate.rem_euclid(tile_size), 0.0);
        }
        let overlaps = |first: WorldRect, second: WorldRect| {
            first.min.x < second.max.x
                && first.max.x > second.min.x
                && first.min.y < second.max.y
                && first.max.y > second.min.y
        };
        for object in &definition.objects {
            let bounds = match object {
                LevelObject::Solid { bounds, .. }
                | LevelObject::Traversal { bounds, .. }
                | LevelObject::Barrier { bounds, .. }
                | LevelObject::Goal { bounds, .. } => Some(*bounds),
                LevelObject::OverlapTrigger { id, bounds, .. } if *id != overlap_trigger_id => {
                    Some(*bounds)
                }
                _ => None,
            };
            assert!(bounds.is_none_or(|bounds| !overlaps(overlap_trigger_bounds, bounds)));
        }
        let trigger_with_player = WorldRect {
            min: overlap_trigger_bounds.min - Vec2::splat(16.0),
            max: overlap_trigger_bounds.max + Vec2::splat(16.0),
        };
        let mut has_clear_approach = false;
        for object in &definition.objects {
            if let LevelObject::Spawn {
                character,
                position,
                ..
            } = object
            {
                assert!(
                    position.x < trigger_with_player.min.x
                        || position.x > trigger_with_player.max.x
                        || position.y < trigger_with_player.min.y
                        || position.y > trigger_with_player.max.y
                );
                let center = (overlap_trigger_bounds.min + overlap_trigger_bounds.max) / 2.0;
                let path = WorldRect {
                    min: Vec2::new(position.x - 16.0, position.y.min(center.y) - 16.0),
                    max: Vec2::new(position.x + 16.0, position.y.max(center.y) + 16.0),
                };
                let blocked = definition.objects.iter().any(|object| match object {
                    LevelObject::Solid { bounds, .. } => overlaps(path, *bounds),
                    LevelObject::Traversal {
                        character: allowed,
                        bounds,
                        ..
                    } if allowed != character => overlaps(path, *bounds),
                    _ => false,
                });
                has_clear_approach |= !blocked;
            }
        }
        assert!(
            has_clear_approach,
            "at least one spawn needs a straight, unobstructed approach to the overlap trigger"
        );
        let mut overlap_triggers = app.world_mut().query::<&OverlapTrigger>();
        assert_eq!(overlap_triggers.iter(app.world()).count(), 4);

        let witch = fixture_player_entity(&mut app, PlayerId::One);
        let mut segment = app
            .world_mut()
            .get_mut::<PlayerMovementSegment>(witch)
            .expect("Witch should have a movement segment");
        let center_x = (overlap_trigger_bounds.min.x + overlap_trigger_bounds.max.x) / 2.0;
        segment.start = Vec2::new(center_x, overlap_trigger_bounds.min.y - 32.0);
        segment.end = Vec2::new(center_x, overlap_trigger_bounds.max.y + 32.0);
        set_frame_delta(&mut app, Duration::ZERO);

        assert_eq!(
            app.world()
                .resource::<InputMappings>()
                .movement(PlayerId::One),
            MovementTransform::Rotate180
        );
        let mut overlap_triggers = app.world_mut().query::<&OverlapTrigger>();
        assert!(
            overlap_triggers
                .iter(app.world())
                .any(|overlap_trigger| overlap_trigger.id == overlap_trigger_id
                    && overlap_trigger.activated)
        );

        app.world_mut()
            .resource_mut::<InputMappings>()
            .set_movement(PlayerId::One, MovementTransform::Identity);
        set_frame_delta(&mut app, Duration::ZERO);
        assert_eq!(
            app.world()
                .resource::<InputMappings>()
                .movement(PlayerId::One),
            MovementTransform::Identity,
            "an activated default overlap trigger must not reapply its feature"
        );
    }

    #[test]
    fn repeated_level_resets_restore_defaults_without_duplicate_entities() {
        let mut definition = LevelDefinition::load_validated(
            "assets/fixtures/level-schema.tmx",
            &["invert_controls", "swap_abilities"],
            &["intro_default"],
        )
        .expect("fixture should validate");
        definition.objects.push(LevelObject::Barrier {
            id: StableObjectId::new(definition.id, 100),
            color: AbilityKind::BlueFireball,
            bounds: WorldRect {
                min: Vec2::new(0.0, 0.0),
                max: Vec2::new(32.0, 32.0),
            },
        });
        let object_count = definition.objects.len();
        let terrain_entity_count = definition
            .ground_terrain
            .iter()
            .map(|terrain| terrain.id)
            .collect::<BTreeSet<_>>()
            .len()
            + usize::from(!definition.ground_terrain.is_empty());
        let expected = object_count + terrain_entity_count;
        let authored_objects = object_count - 2;
        let config = LevelLifecycleConfig::default();
        let mut app = App::new();
        app.add_plugins(AssetPlugin::default())
            .add_plugins(ImagePlugin::default_nearest())
            .add_plugins(bevy::image::TextureAtlasPlugin)
            .insert_resource(TestCycle {
                step: 0,
                definition,
                config,
                tuning: GameTuning::default(),
            })
            .add_systems(Update, run_test_cycle);
        app.update();
        assert_eq!(
            app.world_mut()
                .query_filtered::<Entity, With<LevelOwned>>()
                .iter(app.world())
                .count(),
            expected
        );
        assert_eq!(
            app.world_mut().query::<&Mesh2d>().iter(app.world()).count(),
            terrain_entity_count
        );
        assert_eq!(
            app.world_mut()
                .query::<&AuthoredLevelObject>()
                .iter(app.world())
                .count(),
            authored_objects
        );
        let barriers: Vec<_> = app
            .world_mut()
            .query::<(&BarrierState, &Sprite)>()
            .iter(app.world())
            .map(|(barrier, sprite)| (*barrier, sprite.color))
            .collect();
        assert_eq!(barriers.len(), 2);
        assert!(barriers.contains(&(
            BarrierState {
                id: StableObjectId::new(LevelId::new(7), 9),
                color: AbilityKind::RedFireball,
            },
            Color::srgb(0.82, 0.16, 0.14),
        )));
        assert!(barriers.contains(&(
            BarrierState {
                id: StableObjectId::new(LevelId::new(7), 100),
                color: AbilityKind::BlueFireball,
            },
            Color::srgb(0.18, 0.35, 0.86),
        )));
        let mut stones = app
            .world_mut()
            .query_filtered::<&BarrierState, Without<Sprite>>();
        assert_eq!(stones.single(app.world()).unwrap().id.object(), 15);
        let mut overlap_triggers: Vec<_> = app
            .world_mut()
            .query::<(&OverlapTrigger, Has<Sprite>)>()
            .iter(app.world())
            .map(|(overlap_trigger, has_sprite)| {
                (
                    overlap_trigger.id,
                    overlap_trigger.feature_id.as_str().to_owned(),
                    overlap_trigger.bounds.max - overlap_trigger.bounds.min,
                    overlap_trigger.activated,
                    has_sprite,
                )
            })
            .collect();
        overlap_triggers.sort_by_key(|(id, ..)| *id);
        assert_eq!(
            overlap_triggers,
            [
                (
                    StableObjectId::new(LevelId::new(7), 5),
                    "invert_controls".to_owned(),
                    Vec2::new(64.0, 32.0),
                    false,
                    false,
                ),
                (
                    StableObjectId::new(LevelId::new(7), 6),
                    "swap_abilities".to_owned(),
                    Vec2::new(64.0, 32.0),
                    false,
                    false,
                ),
                (
                    StableObjectId::new(LevelId::new(7), 12),
                    "invert_controls".to_owned(),
                    Vec2::new(64.0, 32.0),
                    false,
                    false,
                ),
            ]
        );
        let players: Vec<_> = app
            .world_mut()
            .query::<(
                &PlayerIdentity,
                &PlayerSpawnId,
                &Transform,
                &PlayerBody,
                &PlayerFacing,
                &Sprite,
            )>()
            .iter(app.world())
            .map(|(identity, spawn_id, transform, body, facing, sprite)| {
                (
                    identity.character(),
                    identity.player_id(),
                    spawn_id.0.level().get(),
                    spawn_id.0.object(),
                    transform.translation.truncate(),
                    body.half_extents,
                    facing.0,
                    sprite.custom_size,
                    sprite.texture_atlas.as_ref().map(|atlas| atlas.index),
                )
            })
            .collect();
        assert_eq!(players.len(), 2);
        assert!(players.contains(&(
            CharacterKind::Witch,
            PlayerId::One,
            7,
            3,
            Vec2::new(-464.0, 272.0),
            Vec2::splat(16.0),
            Vec2::Y,
            Some(Vec2::splat(32.0)),
            Some(0),
        )));
        assert!(players.contains(&(
            CharacterKind::Druid,
            PlayerId::Two,
            7,
            4,
            Vec2::new(496.0, -272.0),
            Vec2::splat(16.0),
            Vec2::Y,
            Some(Vec2::splat(32.0)),
            Some(PLAYER_SPRITE_COLUMNS as usize),
        )));
        let abilities: Vec<_> = app
            .world_mut()
            .query::<(&PlayerIdentity, &AbilitySlots)>()
            .iter(app.world())
            .map(|(identity, slots)| {
                (
                    identity.character(),
                    slots.get(AbilitySlot::One),
                    slots.get(AbilitySlot::Two),
                )
            })
            .collect();
        assert!(abilities.contains(&(CharacterKind::Witch, Some(AbilityKind::RedFireball), None,)));
        assert!(
            abilities.contains(&(CharacterKind::Druid, Some(AbilityKind::BlueFireball), None,))
        );
        let resource_pools: Vec<_> = app
            .world_mut()
            .query::<(&PlayerIdentity, &AbilityResources)>()
            .iter(app.world())
            .map(|(identity, resources)| (identity.player_id(), resources.mana_percent))
            .collect();
        assert_eq!(resource_pools.len(), 2);
        assert!(resource_pools.contains(&(PlayerId::One, 100.0)));
        assert!(resource_pools.contains(&(PlayerId::Two, 100.0)));
        for _ in 0..2 {
            {
                let world = app.world_mut();
                let mut players =
                    world.query::<(&PlayerIdentity, &mut Transform, &mut AbilityResources)>();
                for (identity, mut transform, mut resources) in players.iter_mut(world) {
                    if identity.player_id() == PlayerId::One {
                        transform.translation = Vec3::splat(900.0);
                        resources.mana_percent = 5.0;
                        resources.cooldown_remaining_seconds = 2.0;
                    }
                }
                let mut overlap_triggers = world.query::<&mut OverlapTrigger>();
                for mut overlap_trigger in overlap_triggers.iter_mut(world) {
                    overlap_trigger.activated = true;
                }
                let mut barriers = world.query::<(Entity, &BarrierState)>();
                let barrier = barriers
                    .iter(world)
                    .find(|(_, state)| state.id.object() == 100)
                    .map(|(entity, state)| {
                        assert_eq!(state.color, AbilityKind::BlueFireball);
                        entity
                    });
                if let Some(barrier) = barrier {
                    world.despawn(barrier);
                }
            }

            app.update();
            assert_eq!(
                app.world_mut()
                    .query_filtered::<Entity, With<LevelOwned>>()
                    .iter(app.world())
                    .count(),
                0
            );
            app.update();
            assert_eq!(
                app.world_mut()
                    .query_filtered::<Entity, With<LevelOwned>>()
                    .iter(app.world())
                    .count(),
                expected
            );
            assert_eq!(
                app.world_mut().query::<&Mesh2d>().iter(app.world()).count(),
                terrain_entity_count
            );
            let witch = app
                .world_mut()
                .query::<(&PlayerIdentity, &Transform, &AbilityResources)>()
                .iter(app.world())
                .find(|(identity, _, _)| identity.player_id() == PlayerId::One)
                .map(|(_, transform, resources)| (transform.translation, *resources))
                .expect("reset must restore the Witch");
            assert_eq!(witch.0.truncate(), Vec2::new(-464.0, 272.0));
            assert_eq!(witch.1, AbilityResources::full(&GameTuning::default()));
            assert_eq!(
                app.world_mut()
                    .query::<&BarrierState>()
                    .iter(app.world())
                    .count(),
                3
            );
            assert!(
                app.world_mut()
                    .query::<&OverlapTrigger>()
                    .iter(app.world())
                    .all(|overlap_trigger| !overlap_trigger.activated)
            );
        }
    }

    #[test]
    fn unloading_level_removes_terrain_render_entities_and_blend_field() {
        let definition = LevelDefinition::load_validated(
            "assets/fixtures/level-schema.tmx",
            &["invert_controls", "swap_abilities"],
            &["intro_default"],
        )
        .expect("fixture should validate");
        assert!(!definition.ground_terrain.is_empty());
        let blend_field = TerrainBlendField::from_level(
            &definition,
            &TerrainTextureRegistry::default(),
            TerrainBlendNoiseConfig::default(),
        );
        let mut world = World::new();
        world.insert_resource(LevelLifecycle {
            status: LevelLoadStatus::Ready,
            terrain_blend_field: Some(blend_field),
            definition: Some(definition.clone()),
            ..default()
        });
        world.insert_resource(definition.collision_geometry());
        let terrains: BTreeSet<_> = definition
            .ground_terrain
            .iter()
            .map(|terrain| terrain.id)
            .collect();
        for terrain in terrains {
            world.spawn((
                LevelOwned,
                Name::new(format!("Ground terrain {}", terrain.as_str())),
                Mesh2d(Handle::default()),
                MeshMaterial2d::<ColorMaterial>(Handle::default()),
                Transform::from_xyz(0.0, 0.0, TERRAIN_RENDER_Z),
                Visibility::Visible,
            ));
        }
        world.spawn((
            LevelOwned,
            Name::new("Ground terrain blend overlay"),
            Mesh2d(Handle::default()),
            MeshMaterial2d::<TerrainBlendMaterial>(Handle::default()),
            Transform::from_xyz(0.0, 0.0, TERRAIN_BLEND_RENDER_Z),
            Visibility::Visible,
        ));
        assert!(world.query::<&Mesh2d>().iter(&world).count() > 0);

        world.run_system_once(unload_level).unwrap();

        assert_eq!(world.query::<&Mesh2d>().iter(&world).count(), 0);
        assert_eq!(
            world
                .query_filtered::<Entity, With<LevelOwned>>()
                .iter(&world)
                .count(),
            0
        );
        let lifecycle = world.resource::<LevelLifecycle>();
        assert_eq!(lifecycle.status, LevelLoadStatus::Idle);
        assert!(lifecycle.terrain_blend_field.is_none());
        assert!(lifecycle.definition.is_none());
        assert_eq!(
            world.resource::<CollisionGeometry>(),
            &CollisionGeometry::default()
        );
    }

    #[test]
    fn overlap_trigger_feature_activation_preserves_static_terrain_blend_field() {
        let config = LevelLifecycleConfig {
            definition_path: "assets/fixtures/level-schema.tmx".into(),
            asset_path: "fixtures/level-schema.tmx".into(),
            ..default()
        };
        let (mut app, definition) = m2_fixture_test_app(config);
        let (overlap_trigger_id, overlap_trigger_bounds) = definition
            .objects
            .iter()
            .find_map(|object| match object {
                LevelObject::OverlapTrigger {
                    id,
                    feature_id,
                    bounds,
                } if feature_id.as_str() == "swap_abilities" => Some((*id, *bounds)),
                _ => None,
            })
            .expect("fixture should contain a swap overlap trigger");
        let field = TerrainBlendField::from_level(
            &definition,
            &TerrainTextureRegistry::default(),
            TerrainBlendNoiseConfig::default(),
        );
        let before = field
            .to_weight_image()
            .expect("fixture blend field should serialize")
            .data
            .clone();
        app.world_mut()
            .resource_mut::<LevelLifecycle>()
            .terrain_blend_field = Some(field);
        let player = fixture_player_entity(&mut app, PlayerId::One);
        let mut segment = app
            .world_mut()
            .get_mut::<PlayerMovementSegment>(player)
            .expect("Witch should have a movement segment");
        let center_x = (overlap_trigger_bounds.min.x + overlap_trigger_bounds.max.x) / 2.0;
        segment.start = Vec2::new(center_x, overlap_trigger_bounds.min.y - 32.0);
        segment.end = Vec2::new(center_x, overlap_trigger_bounds.max.y + 32.0);
        set_frame_delta(&mut app, Duration::ZERO);

        let mut overlap_triggers = app.world_mut().query::<&OverlapTrigger>();
        assert!(
            overlap_triggers
                .iter(app.world())
                .any(|overlap_trigger| overlap_trigger.id == overlap_trigger_id
                    && overlap_trigger.activated)
        );
        let after = app
            .world()
            .resource::<LevelLifecycle>()
            .terrain_blend_field
            .as_ref()
            .expect("overlap trigger activation should keep the active terrain field")
            .to_weight_image()
            .expect("active blend field should remain serializable")
            .data
            .clone();
        assert_eq!(before, after);
    }

    #[test]
    fn alternate_preset_assigns_character_slots_without_changing_identity() {
        let config = LevelLifecycleConfig::default();
        let mut definition = LevelDefinition::load("assets/fixtures/level-schema.tmx")
            .expect("test fixture should parse");
        definition.initial_preset = PresetId::new("alternate_colors");
        let feature_ids: Vec<_> = config.feature_registry.feature_ids().collect();
        let preset_ids: Vec<_> = config.feature_registry.preset_ids().collect();
        definition
            .validate(&feature_ids, &preset_ids)
            .expect("alternate preset should be registered");
        let mut app = App::new();
        app.add_plugins(AssetPlugin::default())
            .add_plugins(ImagePlugin::default_nearest())
            .add_plugins(bevy::image::TextureAtlasPlugin)
            .insert_resource(TestCycle {
                step: 0,
                definition,
                config,
                tuning: GameTuning::default(),
            })
            .add_systems(Update, run_test_cycle);
        app.update();

        let players: Vec<_> = app
            .world_mut()
            .query::<(&PlayerIdentity, &AbilitySlots)>()
            .iter(app.world())
            .map(|(identity, slots)| {
                (
                    identity.player_id(),
                    identity.character(),
                    slots.get(AbilitySlot::One),
                )
            })
            .collect();
        assert!(players.contains(&(
            PlayerId::One,
            CharacterKind::Witch,
            Some(AbilityKind::BlueFireball),
        )));
        assert!(players.contains(&(
            PlayerId::Two,
            CharacterKind::Druid,
            Some(AbilityKind::RedFireball),
        )));
    }

    #[test]
    fn invalid_definition_is_rejected_before_loading_state_can_start_playing() {
        let config = LevelLifecycleConfig {
            definition_path: "assets/fixtures/invalid/unknown-feature.tmx".into(),
            ..default()
        };
        let error = super::load_validated_level(&config)
            .expect_err("invalid feature reference must prevent level readiness");
        assert!(error.contains("object 5"));
        let mut lifecycle = LevelLifecycle::default();
        let mut next_state = NextState::Unchanged;
        fail_load(&mut lifecycle, &mut next_state, error.clone());
        assert_eq!(lifecycle.status, LevelLoadStatus::Failed);
        assert_eq!(lifecycle.error.as_deref(), Some(error.as_str()));
        assert!(matches!(next_state, NextState::Pending(GameState::Lobby)));
    }

    #[test]
    fn missing_goal_destination_fails_back_to_the_lobby() {
        let mut config = LevelLifecycleConfig::default();
        config.select_destination("missing-level.tmx");
        let error = load_validated_level(&config)
            .expect_err("a missing goal destination must not enter gameplay");

        assert!(error.contains("assets/levels/missing-level.tmx"));
        let mut lifecycle = LevelLifecycle::default();
        let mut next_state = NextState::Unchanged;
        fail_load(&mut lifecycle, &mut next_state, error);

        assert_eq!(lifecycle.status, LevelLoadStatus::Failed);
        assert!(matches!(next_state, NextState::Pending(GameState::Lobby)));
    }

    #[test]
    fn default_registry_rejects_unknown_initial_preset_ids() {
        let config = LevelLifecycleConfig::default();
        let mut definition = LevelDefinition::load("assets/fixtures/level-schema.tmx")
            .expect("test fixture should parse");
        definition.initial_preset = PresetId::new("not_registered");
        let feature_ids: Vec<_> = config.feature_registry.feature_ids().collect();
        let preset_ids: Vec<_> = config.feature_registry.preset_ids().collect();

        let error = definition
            .validate(&feature_ids, &preset_ids)
            .expect_err("unknown starting presets must be rejected");

        assert!(error.contains("unknown initial_preset_id 'not_registered'"));
    }

    #[test]
    fn immediate_pause_preserves_the_new_countdown_and_rejoin_updates_controls() {
        let (mut app, _) = m2_fixture_test_app(LevelLifecycleConfig::default());
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Loading);
        app.update();
        app.world_mut()
            .resource_mut::<LobbyAssignments>()
            .select_mode(LobbyMode::TwoGamepads);
        app.world_mut().resource_mut::<LevelTimer>().start(Some(73));
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Playing);
        app.update();
        app.update();

        assert_eq!(
            *app.world().resource::<State<GameState>>().get(),
            GameState::Paused
        );
        assert_hud_contains(&mut app, &["1:13", "OFFLINE"]);
        app.world_mut()
            .resource_mut::<LobbyAssignments>()
            .join_gamepad(Entity::PLACEHOLDER);
        app.update();
        assert_hud_contains(&mut app, &["1:13", "STICK/D-PAD", "A"]);
    }

    #[test]
    fn disposable_schema_fixture_runs_the_m2_feature_loop_and_repeated_reset() {
        let config = LevelLifecycleConfig {
            definition_path: "assets/fixtures/level-schema.tmx".into(),
            asset_path: "fixtures/level-schema.tmx".into(),
            ..default()
        };
        let (mut app, definition) = m2_fixture_test_app(config);
        let (overlap_trigger_id, overlap_trigger_bounds) = definition
            .objects
            .iter()
            .find_map(|object| match object {
                LevelObject::OverlapTrigger { id, bounds, .. } if id.object() == 5 => {
                    Some((*id, *bounds))
                }
                _ => None,
            })
            .expect("schema fixture should have an invert overlap trigger");
        let (swap_id, swap_bounds) = definition
            .objects
            .iter()
            .find_map(|object| match object {
                LevelObject::OverlapTrigger { id, bounds, .. } if id.object() == 6 => {
                    Some((*id, *bounds))
                }
                _ => None,
            })
            .expect("schema fixture should have a swap overlap trigger");
        let barrier = definition
            .objects
            .iter()
            .find_map(|object| match object {
                LevelObject::Barrier { id, color, bounds } => Some((*id, *color, *bounds)),
                _ => None,
            })
            .expect("schema fixture should have a barrier");
        let stone = definition
            .objects
            .iter()
            .find_map(|object| match object {
                LevelObject::Destructible { id, .. } => Some(*id),
                _ => None,
            })
            .expect("schema fixture should have a destructible stone");
        let goal_bounds = definition
            .objects
            .iter()
            .find_map(|object| match object {
                LevelObject::Goal { bounds, .. } => Some(*bounds),
                _ => None,
            })
            .expect("schema fixture should have a goal");

        let witch = fixture_player_entity(&mut app, PlayerId::One);
        let mut witch_segment = app
            .world_mut()
            .get_mut::<PlayerMovementSegment>(witch)
            .expect("Witch should have a movement segment");
        witch_segment.start = overlap_trigger_bounds.min - Vec2::X * 32.0;
        witch_segment.end = overlap_trigger_bounds.max + Vec2::X * 32.0;
        let druid = fixture_player_entity(&mut app, PlayerId::Two);
        let mut druid_segment = app
            .world_mut()
            .get_mut::<PlayerMovementSegment>(druid)
            .expect("Druid should have a movement segment");
        let swap_center_x = (swap_bounds.min.x + swap_bounds.max.x) / 2.0;
        druid_segment.start = Vec2::new(swap_center_x, swap_bounds.min.y - 32.0);
        druid_segment.end = Vec2::new(swap_center_x, swap_bounds.max.y + 32.0);
        {
            let mut actions = app.world_mut().resource_mut::<SemanticActionBuffer>();
            actions.push_for_test(ActionEdge {
                player: PlayerId::One,
                action: SemanticAction::Cast,
            });
        }
        set_frame_delta(&mut app, Duration::ZERO);

        assert_eq!(
            app.world()
                .resource::<InputMappings>()
                .movement(PlayerId::One),
            MovementTransform::Rotate180
        );
        assert_eq!(
            app.world()
                .resource::<InputMappings>()
                .movement(PlayerId::Two),
            MovementTransform::Rotate180
        );
        assert_eq!(
            app.world()
                .get::<AbilitySlots>(witch)
                .unwrap()
                .get(AbilitySlot::One),
            Some(AbilityKind::BlueFireball)
        );
        assert_eq!(
            app.world()
                .get::<AbilitySlots>(druid)
                .unwrap()
                .get(AbilitySlot::One),
            Some(AbilityKind::RedFireball)
        );
        assert!(app.world().resource::<InputGate>().is_blocked());
        assert!(
            app.world_mut()
                .resource_mut::<SemanticActionBuffer>()
                .take_pending()
                .is_empty()
        );
        let mut overlap_triggers = app.world_mut().query::<&OverlapTrigger>();
        assert!(
            overlap_triggers
                .iter(app.world())
                .any(|overlap_trigger| overlap_trigger.id == overlap_trigger_id
                    && overlap_trigger.activated)
        );
        assert!(
            overlap_triggers
                .iter(app.world())
                .any(|overlap_trigger| overlap_trigger.id == swap_id && overlap_trigger.activated)
        );
        assert_eq!(
            movement_labels(app.world_mut(), PlayerId::One),
            ["S", "D", "W", "A"]
        );
        assert_hud_contains(
            &mut app,
            &["BLUE FIREBALL", "RED FIREBALL", "100%", "F", "K"],
        );
        assert_eq!(
            app.world().resource::<Time<Virtual>>().relative_speed(),
            0.35
        );
        assert_eq!(
            app.world_mut()
                .query::<&Projectile>()
                .iter(app.world())
                .count(),
            0,
            "cast pressed in the feature frame must be discarded"
        );

        set_frame_delta(&mut app, Duration::ZERO);
        assert!(!app.world().resource::<InputGate>().is_blocked());
        let (barrier_id, barrier_color, barrier_bounds) = barrier;
        assert_eq!(barrier_color, AbilityKind::RedFireball);
        let launch_position = Vec2::new(
            barrier_bounds.min.x - 32.0,
            (barrier_bounds.min.y + barrier_bounds.max.y) / 2.0,
        );
        set_fixture_player_position(&mut app, PlayerId::One, launch_position);
        app.world_mut().get_mut::<PlayerFacing>(witch).unwrap().0 = Vec2::X;
        app.world_mut()
            .resource_mut::<SemanticActionBuffer>()
            .push_for_test(ActionEdge {
                player: PlayerId::One,
                action: SemanticAction::Cast,
            });
        set_frame_delta(&mut app, Duration::ZERO);
        set_frame_delta(&mut app, Duration::from_millis(500));
        let mut projectiles = app.world_mut().query::<&Projectile>();
        assert!(
            projectiles
                .iter(app.world())
                .any(|projectile| projectile.owner == PlayerId::One && projectile.has_reflected)
        );

        set_fixture_player_position(&mut app, PlayerId::Two, launch_position);
        app.world_mut().get_mut::<PlayerFacing>(druid).unwrap().0 = Vec2::X;
        app.world_mut()
            .resource_mut::<SemanticActionBuffer>()
            .push_for_test(ActionEdge {
                player: PlayerId::Two,
                action: SemanticAction::Cast,
            });
        set_frame_delta(&mut app, Duration::ZERO);
        assert_eq!(
            app.world()
                .get::<AbilityResources>(druid)
                .unwrap()
                .mana_percent,
            90.0
        );
        assert_hud_contains(&mut app, &["90%"]);
        set_frame_delta(&mut app, Duration::from_millis(500));
        let mut barriers = app.world_mut().query::<&BarrierState>();
        assert!(
            !barriers
                .iter(app.world())
                .any(|barrier| barrier.id == barrier_id)
        );
        let remaining_barriers: Vec<_> = app
            .world()
            .resource::<CollisionGeometry>()
            .barriers
            .iter()
            .map(|barrier| barrier.id)
            .collect();
        assert_eq!(
            remaining_barriers,
            [stone],
            "the matching shot removes the red barrier; the blue destructible stone must remain"
        );

        let goal_center = (goal_bounds.min + goal_bounds.max) / 2.0;
        set_fixture_player_position(&mut app, PlayerId::One, goal_center);
        set_fixture_player_position(&mut app, PlayerId::Two, goal_center);
        set_frame_delta(&mut app, Duration::ZERO);
        for _ in 0..2 {
            if *app.world().resource::<State<GameState>>().get() == GameState::Complete {
                break;
            }
            app.update();
        }
        assert_eq!(
            *app.world().resource::<State<GameState>>().get(),
            GameState::Complete
        );

        for _ in 0..2 {
            reset_from_debug_key(&mut app);
            assert_eq!(
                app.world().resource::<Time<Virtual>>().relative_speed(),
                1.0
            );
            assert_eq!(
                app.world()
                    .resource::<InputMappings>()
                    .movement(PlayerId::One),
                MovementTransform::Identity
            );
            assert_eq!(
                movement_labels(app.world_mut(), PlayerId::One),
                ["W", "A", "S", "D"]
            );
            let mut level_entities = app.world_mut().query_filtered::<Entity, With<LevelOwned>>();
            assert_eq!(
                level_entities.iter(app.world()).count(),
                definition.objects.len()
            );
            let mut projectiles = app.world_mut().query::<&Projectile>();
            assert_eq!(projectiles.iter(app.world()).count(), 0);
            let mut overlap_triggers = app.world_mut().query::<&OverlapTrigger>();
            assert!(
                overlap_triggers
                    .iter(app.world())
                    .all(|overlap_trigger| !overlap_trigger.activated)
            );
        }
    }
}
