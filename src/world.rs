use bevy::prelude::*;
use bevy_ecs_tiled::prelude::*;

use crate::state::GameState;

pub mod level;
pub mod lifecycle;
pub mod terrain;
pub mod terrain_blending;
pub mod terrain_rendering;

const DEFAULT_LEVEL_ASSET_PATH: &str = "levels/level-001.tmx";
const DEFAULT_LEVEL_DEFINITION_PATH: &str = "assets/levels/level-001.tmx";

pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(TiledPlugin::default())
            .add_plugins(terrain_blending::TerrainBlendPlugin)
            .add_plugins(lifecycle::LevelLifecyclePlugin)
            .add_plugins(terrain::TerrainTextureRegistryPlugin)
            .add_systems(OnEnter(GameState::Loading), unload_lobby_preview)
            .add_systems(OnEnter(GameState::Lobby), load_default_level_preview);
    }
}

#[derive(Component)]
struct LobbyPreview;

fn load_default_level_preview(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands
        .spawn((
            LobbyPreview,
            Name::new("Default level preview"),
            TiledMap(asset_server.load(DEFAULT_LEVEL_ASSET_PATH)),
            TilemapAnchor::Center,
        ))
        .observe(log_default_level_loaded);
}

fn unload_lobby_preview(mut commands: Commands, previews: Query<Entity, With<LobbyPreview>>) {
    for entity in &previews {
        commands.entity(entity).despawn();
    }
}

fn log_default_level_loaded(_: On<TiledEvent<MapCreated>>) {
    info!("Loaded default Tiled level preview");
}

#[cfg(test)]
mod tests {
    use bevy::{prelude::*, state::app::StatesPlugin};
    use bevy_ecs_tiled::tiled::Loader;

    use super::{
        DEFAULT_LEVEL_ASSET_PATH, DEFAULT_LEVEL_DEFINITION_PATH, LobbyPreview, unload_lobby_preview,
    };
    use crate::state::{GameFlowPlugin, GameState};

    const TEST_LEVEL_PATH: &str = "assets/levels/level-001.tmx";

    #[test]
    fn default_gameplay_level_points_at_level_001() {
        assert_eq!(DEFAULT_LEVEL_ASSET_PATH, "levels/level-001.tmx");
        assert_eq!(DEFAULT_LEVEL_DEFINITION_PATH, "assets/levels/level-001.tmx");
    }

    #[test]
    fn default_level_asset_resolves_its_relative_tileset_and_image() {
        let mut loader = Loader::new();
        let map = loader
            .load_tmx_map(DEFAULT_LEVEL_DEFINITION_PATH)
            .expect("default level should resolve its relative tileset and image");

        assert_eq!((map.width, map.height), (32, 40));
        assert_eq!(map.tilesets().len(), 3);
        assert_eq!(map.tilesets()[2].name, "ancient-courtyard-001");
    }

    #[test]
    fn level_001_has_visual_and_gameplay_layers_with_local_tileset() {
        let mut loader = Loader::new();
        let map = loader
            .load_tmx_map(TEST_LEVEL_PATH)
            .expect("production map should resolve its relative tileset and image");

        assert_eq!((map.width, map.height), (32, 40));
        assert_eq!(map.tilesets().len(), 3);
        assert_eq!(map.tilesets()[2].name, "ancient-courtyard-001");
        assert_eq!(map.tilesets()[1].wang_sets.len(), 1);
        assert_eq!(map.tilesets()[1].wang_sets[0].wang_colors.len(), 10);
        assert_eq!(map.tilesets()[1].wang_sets[0].wang_tiles.len(), 10);
        let layers: Vec<_> = map.layers().collect();
        assert_eq!(
            layers
                .iter()
                .map(|layer| layer.name.as_str())
                .collect::<Vec<_>>(),
            ["Ground", "Decoration", "Collision", "Traversal", "Gameplay"]
        );
        assert!(layers[0].as_tile_layer().unwrap().get_tile(0, 0).is_some());
        assert!(layers[1].as_tile_layer().unwrap().get_tile(0, 0).is_some());
        assert!(
            layers[2..]
                .iter()
                .all(|layer| layer.as_object_layer().is_some())
        );
    }

    #[test]
    fn lobby_preview_is_removed_when_gameplay_loading_starts() {
        let mut app = App::new();
        app.add_plugins(StatesPlugin)
            .add_plugins(GameFlowPlugin)
            .add_systems(OnEnter(GameState::Loading), unload_lobby_preview);
        let preview = app.world_mut().spawn(LobbyPreview).id();
        app.update();
        GameState::Lobby.request_transition(
            GameState::Loading,
            &mut app.world_mut().resource_mut::<NextState<GameState>>(),
        );
        app.update();

        assert!(app.world().get::<LobbyPreview>(preview).is_none());
    }
}
