mod effects;

pub use effects::SoundEffectsPlugin;

use std::path::PathBuf;

use bevy::{
    asset::LoadState,
    audio::{
        AudioPlayer, AudioSink, AudioSinkPlayback, AudioSource, GlobalVolume, PlaybackSettings,
        Volume,
    },
    prelude::*,
};

use crate::{state::GameState, world::lifecycle::LevelLifecycle};

const BACKGROUND_MUSIC_VOLUME: f32 = 0.16;
const MUSIC_FADE_SECONDS: f32 = 1.0;

#[derive(Resource)]
struct MusicMix {
    selected_track: Option<Handle<AudioSource>>,
    fade_progress: f32,
}

impl Default for MusicMix {
    fn default() -> Self {
        Self {
            selected_track: None,
            fade_progress: 1.0,
        }
    }
}

#[derive(Component)]
struct MusicFade {
    start_power: f32,
    target_power: f32,
}

impl MusicFade {
    fn new(start_power: f32, target_power: f32) -> Self {
        Self {
            start_power,
            target_power,
        }
    }

    fn power(&self, progress: f32) -> f32 {
        // Interpolate power so the sum stays constant across a crossfade.
        self.start_power * (1.0 - progress) + self.target_power * progress
    }

    fn retarget(&mut self, progress: f32, target_power: f32) {
        *self = Self::new(self.power(progress), target_power);
    }
}

pub struct GameplayMusicPlugin;

impl Plugin for GameplayMusicPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MusicMix>()
            .add_systems(OnEnter(GameState::Playing), select_level_music)
            .add_systems(
                Update,
                (
                    advance_music_fade.run_if(in_state(GameState::Playing)),
                    sync_gameplay_music,
                )
                    .chain(),
            );
    }
}

fn select_level_music(
    mut commands: Commands,
    lifecycle: Res<LevelLifecycle>,
    assets: Res<AssetServer>,
    mut mix: ResMut<MusicMix>,
    mut tracks: Query<(&AudioPlayer, &mut MusicFade)>,
) {
    let desired = lifecycle
        .music_path()
        .map(|path| assets.load(PathBuf::from(path)));
    if mix.selected_track == desired {
        return;
    }

    let mut track_exists = false;
    for (player, mut fade) in &mut tracks {
        let keep = desired.as_ref() == Some(&player.0);
        track_exists |= keep;
        fade.retarget(mix.fade_progress, if keep { 1.0 } else { 0.0 });
    }
    if let Some(track) = &desired
        && !track_exists
    {
        commands.spawn((
            Name::new("Level music"),
            AudioPlayer::new(track.clone()),
            PlaybackSettings::LOOP.with_volume(Volume::SILENT).paused(),
            MusicFade::new(0.0, 1.0),
        ));
    }
    *mix = MusicMix {
        selected_track: desired,
        fade_progress: 0.0,
    };
}

fn advance_music_fade(time: Res<Time<Real>>, assets: Res<AssetServer>, mut mix: ResMut<MusicMix>) {
    if mix.fade_progress >= 1.0 {
        return;
    }
    // Keep the outgoing track audible while the incoming asset is loading.
    if mix.selected_track.as_ref().is_some_and(|track| {
        matches!(
            assets.get_load_state(track.id()),
            Some(LoadState::NotLoaded | LoadState::Loading)
        )
    }) {
        return;
    }

    mix.fade_progress = (mix.fade_progress + time.delta_secs() / MUSIC_FADE_SECONDS).min(1.0);
}

fn sync_gameplay_music(
    mut commands: Commands,
    state: Res<State<GameState>>,
    mix: Res<MusicMix>,
    global_volume: Res<GlobalVolume>,
    mut tracks: Query<(
        Entity,
        &MusicFade,
        &mut PlaybackSettings,
        Option<&mut AudioSink>,
    )>,
) {
    let playing = *state.get() == GameState::Playing;
    for (entity, fade, mut settings, sink) in &mut tracks {
        let power = fade.power(mix.fade_progress);
        if power == 0.0 && fade.target_power == 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        let volume = Volume::Linear(BACKGROUND_MUSIC_VOLUME * power.sqrt());
        if let Some(mut sink) = sink {
            sink.set_volume(volume * global_volume.volume);
            match (playing, sink.is_paused()) {
                (true, true) => sink.play(),
                (false, false) => sink.pause(),
                _ => {}
            }
        } else {
            // Bevy may create the sink after this update, even while paused.
            settings.volume = volume;
            settings.paused = !playing;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::{
        asset::AssetPlugin, audio::PlaybackMode, state::app::StatesPlugin, time::TimeUpdateStrategy,
    };

    use super::*;

    #[test]
    fn interrupting_a_crossfade_keeps_both_tracks_at_their_current_power() {
        let mut outgoing = MusicFade::new(1.0, 0.0);
        let mut incoming = MusicFade::new(0.0, 1.0);

        outgoing.retarget(0.25, 1.0);
        incoming.retarget(0.25, 0.0);

        assert_eq!(outgoing.power(0.0), 0.75);
        assert_eq!(incoming.power(0.0), 0.25);
        assert_eq!(outgoing.power(0.5) + incoming.power(0.5), 1.0);
        assert_eq!(outgoing.power(1.0), 1.0);
        assert_eq!(incoming.power(1.0), 0.0);
    }

    #[test]
    fn music_fades_use_real_time_only_while_playing() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default(), StatesPlugin))
            .init_state::<GameState>()
            .init_resource::<GlobalVolume>()
            .init_resource::<LevelLifecycle>()
            .insert_resource(MusicMix {
                fade_progress: 0.0,
                ..default()
            })
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                250,
            )))
            .add_plugins(GameplayMusicPlugin);
        let outgoing = app
            .world_mut()
            .spawn((MusicFade::new(1.0, 0.0), PlaybackSettings::LOOP))
            .id();
        let incoming = app
            .world_mut()
            .spawn((MusicFade::new(0.0, 1.0), PlaybackSettings::LOOP))
            .id();
        app.update();
        app.world_mut().resource_mut::<Time<Virtual>>().pause();

        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Playing);
        app.update();
        app.update();
        for entity in [outgoing, incoming] {
            let settings = app.world().get::<PlaybackSettings>(entity).unwrap();
            assert!(matches!(settings.mode, PlaybackMode::Loop));
            assert!(!settings.paused);
            let gain = settings.volume.to_linear() / BACKGROUND_MUSIC_VOLUME;
            assert!((gain * gain - 0.5).abs() < 1e-6);
        }

        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Paused);
        app.update();
        app.update();
        let settings = app.world().get::<PlaybackSettings>(incoming).unwrap();
        assert!(settings.paused);
        assert_eq!(app.world().resource::<MusicMix>().fade_progress, 0.5);

        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Playing);
        app.update();
        app.update();
        assert!(app.world().get_entity(outgoing).is_err());
        let settings = app.world().get::<PlaybackSettings>(incoming).unwrap();
        assert_eq!(settings.volume.to_linear(), BACKGROUND_MUSIC_VOLUME);
    }
}
