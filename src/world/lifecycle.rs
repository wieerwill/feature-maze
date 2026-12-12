use bevy::{asset::RecursiveDependencyLoadState, prelude::*};
use bevy_ecs_tiled::prelude::{TiledMap, TiledMapAsset, TilemapAnchor};

use crate::{
    model::{CharacterKind, PlayerId, PlayerIdentity, StableObjectId},
    player::{PlayerBody, PlayerFacing},
    state::GameState,
};

use super::{
    DEFAULT_LEVEL_ASSET_PATH, DEFAULT_LEVEL_DEFINITION_PATH,
    level::{CollisionGeometry, LevelDefinition, LevelObject},
};

const FEATURES: [&str; 2] = ["invert_controls", "swap_abilities"];
const PRESETS: [&str; 1] = ["intro_default"];

#[derive(Resource, Clone, Debug)]
pub struct LevelLifecycleConfig {
    pub definition_path: String,
    pub asset_path: String,
    pub feature_ids: Vec<String>,
    pub preset_ids: Vec<String>,
}

impl Default for LevelLifecycleConfig {
    fn default() -> Self {
        Self {
            definition_path: DEFAULT_LEVEL_DEFINITION_PATH.into(),
            asset_path: DEFAULT_LEVEL_ASSET_PATH.into(),
            feature_ids: FEATURES.iter().map(|id| (*id).into()).collect(),
            preset_ids: PRESETS.iter().map(|id| (*id).into()).collect(),
        }
    }
}

#[derive(Resource, Default)]
pub struct LevelLifecycle {
    pub status: LevelLoadStatus,
    pub error: Option<String>,
    definition: Option<LevelDefinition>,
    handle: Option<Handle<TiledMapAsset>>,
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
    fn build(&self, app: &mut App) {
        app.init_resource::<LevelLifecycleConfig>()
            .init_resource::<LevelLifecycle>()
            .init_resource::<CollisionGeometry>()
            .add_systems(OnEnter(GameState::Loading), begin_level_load)
            .add_systems(
                Update,
                finish_level_load.run_if(in_state(GameState::Loading)),
            )
            .add_systems(OnEnter(GameState::Complete), unload_level);
    }
}

fn begin_level_load(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    config: Res<LevelLifecycleConfig>,
    mut lifecycle: ResMut<LevelLifecycle>,
    mut geometry: ResMut<CollisionGeometry>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    lifecycle.error = None;
    *geometry = CollisionGeometry::default();
    let definition = match load_validated_level(&config) {
        Ok(definition) => definition,
        Err(error) => {
            fail_load(&mut lifecycle, &mut next_state, error);
            return;
        }
    };

    let handle = asset_server.load(config.asset_path.clone());
    commands.spawn((
        LevelOwned,
        Name::new("Active Tiled level"),
        TiledMap(handle.clone()),
        TilemapAnchor::Center,
    ));
    lifecycle.definition = Some(definition);
    lifecycle.handle = Some(handle);
    lifecycle.status = LevelLoadStatus::WaitingForAssets;
}

fn load_validated_level(config: &LevelLifecycleConfig) -> Result<LevelDefinition, String> {
    let features: Vec<_> = config.feature_ids.iter().map(String::as_str).collect();
    let presets: Vec<_> = config.preset_ids.iter().map(String::as_str).collect();
    LevelDefinition::load_validated(&config.definition_path, &features, &presets)
}

fn finish_level_load(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut lifecycle: ResMut<LevelLifecycle>,
    mut geometry: ResMut<CollisionGeometry>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if lifecycle.status != LevelLoadStatus::WaitingForAssets {
        return;
    }
    let Some(handle) = lifecycle.handle.as_ref() else {
        return;
    };
    match asset_server.recursive_dependency_load_state(handle) {
        RecursiveDependencyLoadState::Failed(error) => {
            let error = error.to_string();
            despawn_level_entities(&mut commands);
            fail_load(&mut lifecycle, &mut next_state, error);
        }
        RecursiveDependencyLoadState::Loaded => {
            let definition = lifecycle
                .definition
                .as_ref()
                .expect("loading has a definition");
            *geometry = definition.collision_geometry();
            spawn_level_objects(&mut commands, definition);
            lifecycle.status = LevelLoadStatus::Ready;
            GameState::Loading.request_transition(GameState::Playing, &mut next_state);
        }
        _ => {}
    }
}

fn fail_load(lifecycle: &mut LevelLifecycle, next_state: &mut NextState<GameState>, error: String) {
    error!("Level load failed: {error}");
    lifecycle.status = LevelLoadStatus::Failed;
    lifecycle.error = Some(error);
    lifecycle.definition = None;
    lifecycle.handle = None;
    next_state.set(GameState::Lobby);
}

fn spawn_level_objects(commands: &mut Commands, definition: &LevelDefinition) {
    for object in &definition.objects {
        match object {
            LevelObject::Spawn {
                id,
                character,
                position,
            } => spawn_player(commands, *id, *character, *position),
            _ => {
                let id = object_id(object);
                commands.spawn((
                    LevelOwned,
                    Name::new(format!("Level {} object {}", definition.id.get(), id)),
                    AuthoredLevelObject(object.clone()),
                ));
            }
        }
    }
}

fn spawn_player(
    commands: &mut Commands,
    spawn_id: StableObjectId,
    character: CharacterKind,
    position: Vec2,
) {
    let (player, name, color, size) = match character {
        CharacterKind::Witch => (
            PlayerId::One,
            "Witch",
            Color::srgb(0.75, 0.35, 0.82),
            Vec2::new(22.0, 28.0),
        ),
        CharacterKind::Druid => (
            PlayerId::Two,
            "Druid",
            Color::srgb(0.35, 0.75, 0.42),
            Vec2::new(28.0, 22.0),
        ),
    };
    commands.spawn((
        LevelOwned,
        Name::new(name),
        PlayerIdentity::for_player(player),
        PlayerFacing::default(),
        PlayerSpawnId(spawn_id),
        PlayerBody {
            half_extents: Vec2::splat(16.0),
        },
        Sprite::from_color(color, size),
        Transform::from_translation(position.extend(2.0)),
    ));
}

fn object_id(object: &LevelObject) -> u32 {
    match object {
        LevelObject::Spawn { id, .. }
        | LevelObject::Solid { id, .. }
        | LevelObject::Traversal { id, .. }
        | LevelObject::Barrier { id, .. }
        | LevelObject::Trap { id, .. }
        | LevelObject::Checkpoint { id, .. }
        | LevelObject::Respawn { id, .. }
        | LevelObject::Goal { id, .. } => id.object(),
    }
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
    lifecycle.definition = None;
    lifecycle.handle = None;
}

#[cfg(test)]
mod tests {
    use bevy::prelude::*;

    use super::{
        AuthoredLevelObject, LevelLifecycle, LevelLifecycleConfig, LevelLoadStatus, LevelOwned,
        PlayerFacing, PlayerIdentity, PlayerSpawnId, despawn_level_entities, fail_load,
        load_validated_level, spawn_level_objects,
    };
    use crate::{
        model::{CharacterKind, PlayerId},
        player::PlayerBody,
        state::GameState,
        world::level::LevelDefinition,
    };

    #[derive(Resource)]
    struct TestCycle {
        step: u8,
        definition: LevelDefinition,
    }

    fn run_test_cycle(mut commands: Commands, mut cycle: ResMut<TestCycle>) {
        match cycle.step {
            0 | 2 => {
                spawn_level_objects(&mut commands, &cycle.definition);
                cycle.step += 1;
            }
            1 => {
                despawn_level_entities(&mut commands);
                cycle.step += 1;
            }
            _ => {}
        }
    }

    #[test]
    fn default_gameplay_map_validates() {
        let definition = load_validated_level(&LevelLifecycleConfig::default())
            .expect("the map the game starts must validate");

        assert_eq!(definition.size_tiles, UVec2::new(32, 40));
    }

    #[test]
    fn scrolling_fixture_config_loads_and_validates() {
        let config = LevelLifecycleConfig {
            definition_path: "assets/fixtures/level-scroll.tmx".into(),
            asset_path: "fixtures/level-scroll.tmx".into(),
            ..LevelLifecycleConfig::default()
        };
        let definition = load_validated_level(&config).expect("gameplay fixture should validate");

        assert_eq!(definition.size_tiles, UVec2::new(32, 40));
    }

    #[test]
    fn repeated_load_unload_has_no_duplicate_level_entities() {
        let definition = LevelDefinition::load_validated(
            "assets/fixtures/level-schema.tmx",
            &["invert_controls", "swap_abilities"],
            &["intro_default"],
        )
        .expect("fixture should validate");
        let expected = definition.objects.len();
        let authored_objects = expected - 2;
        let mut app = App::new();
        app.insert_resource(TestCycle {
            step: 0,
            definition,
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
            app.world_mut()
                .query::<&AuthoredLevelObject>()
                .iter(app.world())
                .count(),
            authored_objects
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
                    sprite.color,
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
            Some(Vec2::new(22.0, 28.0)),
            Color::srgb(0.75, 0.35, 0.82),
        )));
        assert!(players.contains(&(
            CharacterKind::Druid,
            PlayerId::Two,
            7,
            4,
            Vec2::new(496.0, -272.0),
            Vec2::splat(16.0),
            Vec2::Y,
            Some(Vec2::new(28.0, 22.0)),
            Color::srgb(0.35, 0.75, 0.42),
        )));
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
}
