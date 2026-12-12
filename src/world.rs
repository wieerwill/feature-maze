use bevy::prelude::*;
use bevy_ecs_tiled::prelude::*;

use crate::state::GameState;

pub mod level;
pub mod lifecycle;

pub struct WorldPlugin;

#[derive(Component, Reflect, Default, Debug)]
#[reflect(Component, Default, Debug)]
pub struct FixtureMarker {
    pub purpose: String,
}

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        let tiled_plugin = TiledPlugin {
            types_export_file: Some("target/tiled-types.json".into()),
            types_filter: TiledFilter::from(["bevy_nix_template::world::FixtureMarker"]),
        };

        app.register_type::<FixtureMarker>()
            .add_plugins(tiled_plugin)
            .add_plugins(lifecycle::LevelLifecyclePlugin)
            .add_systems(OnEnter(GameState::Loading), unload_lobby_preview)
            .add_systems(Startup, load_fixture);
    }
}

#[derive(Component)]
struct LobbyPreview;

fn load_fixture(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands
        .spawn((
            LobbyPreview,
            Name::new("Starter Tiled fixture"),
            TiledMap(asset_server.load("fixtures/starter.tmx")),
            TilemapAnchor::Center,
        ))
        .observe(log_fixture_loaded);
}

fn unload_lobby_preview(mut commands: Commands, previews: Query<Entity, With<LobbyPreview>>) {
    for entity in &previews {
        commands.entity(entity).despawn();
    }
}

fn log_fixture_loaded(event: On<TiledEvent<MapCreated>>, markers: Query<&FixtureMarker>) {
    let Ok(marker) = markers.get(event.origin) else {
        error!("Starter Tiled fixture loaded without its reflected marker");
        return;
    };

    info!("Loaded Tiled fixture: {}", marker.purpose);
}

#[cfg(test)]
mod tests {
    use bevy::{prelude::*, state::app::StatesPlugin};
    use bevy_ecs_tiled::tiled::{Loader, PropertyValue};

    use super::{LobbyPreview, unload_lobby_preview};
    use crate::state::{GameFlowPlugin, GameState};

    #[test]
    fn starter_fixture_has_a_finite_map_and_local_tileset() {
        let mut loader = Loader::new();
        let map = loader
            .load_tmx_map("assets/fixtures/starter.tmx")
            .expect("starter fixture should parse with its relative tileset");

        assert_eq!((map.width, map.height), (12, 8));
        assert_eq!(map.tilesets().len(), 1);
        assert!(matches!(
            map.properties.get("fixture_marker"),
            Some(PropertyValue::ClassValue { property_type, properties })
                if property_type == "bevy_nix_template::world::FixtureMarker"
                    && matches!(properties.get("purpose"), Some(PropertyValue::StringValue(value)) if value == "disposable")
        ));
    }

    #[test]
    fn scrolling_fixture_has_visual_and_gameplay_layers_with_local_tileset() {
        let mut loader = Loader::new();
        let map = loader
            .load_tmx_map("assets/fixtures/level-scroll.tmx")
            .expect("scrolling fixture should resolve its relative tileset and image");

        assert_eq!((map.width, map.height), (32, 40));
        assert_eq!(map.tilesets().len(), 1);
        let layers: Vec<_> = map.layers().collect();
        assert_eq!(
            layers
                .iter()
                .map(|layer| layer.name.as_str())
                .collect::<Vec<_>>(),
            ["Ground", "Decoration", "Collision", "Traversal", "Gameplay"]
        );
        assert!(layers[0].as_tile_layer().unwrap().get_tile(0, 0).is_some());
        assert!(layers[1].as_tile_layer().unwrap().get_tile(15, 2).is_some());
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
