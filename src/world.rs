use bevy::prelude::*;
use bevy_ecs_tiled::prelude::*;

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
            .add_systems(Startup, load_fixture);
    }
}

fn load_fixture(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands
        .spawn((
            Name::new("Starter Tiled fixture"),
            TiledMap(asset_server.load("fixtures/starter.tmx")),
            TilemapAnchor::Center,
        ))
        .observe(log_fixture_loaded);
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
    use bevy_ecs_tiled::tiled::{Loader, PropertyValue};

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
}
