use bevy::{
    audio::{AudioPlayer, AudioSink, AudioSinkPlayback, PlaybackSettings, Volume},
    prelude::*,
};

use crate::state::GameState;

const BACKGROUND_MUSIC_PATH: &str = "audio/forest_frolic_loop.ogg";
const BACKGROUND_MUSIC_VOLUME: f32 = 0.16;

#[derive(Component)]
struct GameplayMusic;

pub struct GameplayMusicPlugin;

impl Plugin for GameplayMusicPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, start_gameplay_music)
            .add_systems(Update, sync_gameplay_music);
    }
}

fn start_gameplay_music(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn((
        GameplayMusic,
        AudioPlayer::new(asset_server.load(BACKGROUND_MUSIC_PATH)),
        gameplay_music_settings(),
    ));
}

fn gameplay_music_settings() -> PlaybackSettings {
    PlaybackSettings {
        volume: Volume::Linear(BACKGROUND_MUSIC_VOLUME),
        paused: true,
        ..PlaybackSettings::LOOP
    }
}

fn should_play_music(state: GameState) -> bool {
    state == GameState::Playing
}

fn sync_gameplay_music(
    state: Res<State<GameState>>,
    sinks: Query<&AudioSink, With<GameplayMusic>>,
) {
    let should_play = should_play_music(*state.get());
    for sink in &sinks {
        match (should_play, sink.is_paused()) {
            (true, true) => sink.play(),
            (false, false) => sink.pause(),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::{
        asset::AssetPlugin,
        audio::{AudioPlugin, PlaybackMode},
        prelude::*,
    };

    use super::{GameplayMusic, gameplay_music_settings, should_play_music, start_gameplay_music};
    use crate::state::GameState;

    #[test]
    fn background_music_loops_and_starts_paused() {
        let settings = gameplay_music_settings();

        assert!(matches!(settings.mode, PlaybackMode::Loop));
        assert!(settings.paused);
    }

    #[test]
    fn background_music_runs_only_during_gameplay() {
        assert!(should_play_music(GameState::Playing));
        assert!(!should_play_music(GameState::Lobby));
        assert!(!should_play_music(GameState::Paused));
        assert!(!should_play_music(GameState::Complete));
    }

    #[test]
    fn missing_music_asset_does_not_block_app_startup() {
        let asset_root = "assets/missing-audio-test";
        assert!(!std::path::Path::new(asset_root).exists());

        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            AssetPlugin {
                file_path: asset_root.into(),
                ..default()
            },
            AudioPlugin::default(),
        ))
        .add_systems(Startup, start_gameplay_music);
        app.update();

        let mut music = app
            .world_mut()
            .query_filtered::<Entity, With<GameplayMusic>>();
        assert_eq!(music.iter(app.world()).count(), 1);
    }
}
