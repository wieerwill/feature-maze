use bevy::prelude::*;

pub mod audio;
pub mod camera;
pub mod input;
pub mod model;
pub mod player;
pub mod state;
pub mod world;

fn main() {
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(ImagePlugin::default_nearest())
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Feature Labyrinth - Tiled Fixture".into(),
                        resolution: (1280, 720).into(),
                        mode: camera::initial_window_mode(),
                        ..default()
                    }),
                    ..default()
                }),
        )
        .init_resource::<model::GameTuning>()
        .add_plugins(state::GameFlowPlugin)
        .add_plugins(audio::GameplayMusicPlugin)
        .add_plugins(input::LobbyPlugin)
        .add_plugins(player::PlayerPlugin)
        .add_plugins(camera::ViewportPlugin)
        .add_plugins(world::WorldPlugin)
        .run();
}
