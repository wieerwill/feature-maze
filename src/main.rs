use bevy::prelude::*;

pub mod abilities;
pub mod audio;
pub mod camera;
pub mod checkpoint;
pub mod debug;
pub mod doors;
pub mod feature_feedback;
pub mod features;
pub mod goal;
pub mod input;
mod leaderboard;
pub mod level_timer;
pub mod model;
pub mod player;
pub mod slow_motion;
pub mod state;
pub mod ui;
pub mod world;

/// Starts the local two-player game with a shared window and nearest-neighbor sprite sampling.
fn main() {
    let asset_plugin = if cfg!(target_arch = "wasm32") {
        bevy::asset::AssetPlugin {
            meta_check: bevy::asset::AssetMetaCheck::Never,
            ..default()
        }
    } else {
        default()
    };

    App::new()
        .add_plugins(
            DefaultPlugins
                .set(asset_plugin)
                .set(ImagePlugin::default_nearest())
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Feature Maze".into(),
                        resolution: (1280, 720).into(),
                        mode: if cfg!(target_arch = "wasm32") {
                            bevy::window::WindowMode::Windowed
                        } else {
                            camera::initial_window_mode()
                        },
                        canvas: cfg!(target_arch = "wasm32").then(|| "#game-canvas".to_owned()),
                        fit_canvas_to_parent: cfg!(target_arch = "wasm32"),
                        ..default()
                    }),
                    ..default()
                }),
        )
        .init_resource::<model::GameTuning>()
        .add_plugins(state::GameFlowPlugin)
        .add_plugins(debug::DebugPlugin)
        .add_plugins(abilities::AbilityPlugin)
        .add_plugins(features::FeaturePlugin)
        .add_plugins(feature_feedback::FeatureFeedbackPlugin)
        .add_plugins(slow_motion::SlowMotionPlugin)
        .add_plugins(audio::GameplayMusicPlugin)
        .add_plugins(audio::SoundEffectsPlugin)
        .add_plugins(input::LobbyPlugin)
        .add_plugins(player::PlayerPlugin)
        .add_plugins(camera::ViewportPlugin)
        .add_plugins(world::WorldPlugin)
        .add_plugins(checkpoint::CheckpointPlugin)
        .add_plugins(level_timer::LevelTimerPlugin)
        .add_plugins(goal::GoalPlugin)
        .add_plugins(leaderboard::plugin)
        .add_plugins(ui::HudPlugin)
        .add_plugins(ui::menus)
        .run();
}
