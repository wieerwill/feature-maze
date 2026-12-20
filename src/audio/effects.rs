use bevy::{audio::Volume, prelude::*};

use crate::{
    abilities::AbilityOutcome,
    checkpoint::AuthoredCheckpoint,
    features::{FeatureApplied, OneShotTrap},
    goal::GoalReached,
    input::MenuActivated,
    model::AbilityKind,
    state::{GameState, GameplaySet},
};

pub struct SoundEffectsPlugin;

impl Plugin for SoundEffectsPlugin {
    /// Plays gameplay cues after outcomes are resolved and allows menu clicks in any state.
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, preload_effects)
            .add_observer(play_menu_click)
            .add_systems(
                Update,
                (play_ability_effects, play_feature_effects, play_goal_jingle)
                    .in_set(GameplaySet::Presentation),
            )
            .add_systems(Last, discard_unplayed_effects);
    }
}

#[derive(Resource)]
struct Effects {
    menu_click: Handle<AudioSource>,
    red: Handle<AudioSource>,
    blue: Handle<AudioSource>,
    reflection: Handle<AudioSource>,
    barrier_break: Handle<AudioSource>,
    checkpoint: Handle<AudioSource>,
    trap: Handle<AudioSource>,
    complete: Handle<AudioSource>,
}

fn preload_effects(mut commands: Commands, assets: Res<AssetServer>) {
    commands.insert_resource(Effects {
        menu_click: assets.load("audio/sfx/UI Button Click.ogg"),
        red: assets.load("audio/sfx/Fire 3 - Rpg.ogg"),
        blue: assets.load("audio/sfx/Soft Magic Spell Cast Whoosh (Fantasy RPG).ogg"),
        reflection: assets.load("audio/sfx/Ping Sound Ricochet.ogg"),
        barrier_break: assets.load("audio/sfx/Heavy glass break 1.ogg"),
        checkpoint: assets.load("audio/sfx/Magic Enchantment.ogg"),
        trap: assets.load("audio/sfx/Power down - Rpg.ogg"),
        complete: assets.load("audio/sfx/Complete.ogg"),
    });
}

#[derive(Component)]
struct SoundEffect;

fn one_shot(name: &'static str, clip: &Handle<AudioSource>, volume: f32) -> impl Bundle {
    (
        Name::new(name),
        SoundEffect,
        AudioPlayer::new(clip.clone()),
        PlaybackSettings::DESPAWN.with_volume(Volume::Linear(volume)),
    )
}

fn play_menu_click(_: On<MenuActivated>, mut commands: Commands, clips: Res<Effects>) {
    commands.spawn(one_shot("Menu click", &clips.menu_click, 0.35));
}

fn play_ability_effects(
    mut commands: Commands,
    clips: Res<Effects>,
    mut abilities: MessageReader<AbilityOutcome>,
) {
    for outcome in abilities.read() {
        let (clip, volume) = match outcome {
            AbilityOutcome::Cast(AbilityKind::RedFireball) => (&clips.red, 0.22),
            AbilityOutcome::Cast(AbilityKind::BlueFireball) => (&clips.blue, 0.25),
            AbilityOutcome::Reflected => (&clips.reflection, 0.32),
            AbilityOutcome::BarrierDestroyed => (&clips.barrier_break, 0.4),
        };
        commands.spawn((
            one_shot("Ability sound effect", clip, volume),
            DespawnOnExit(GameState::Playing),
        ));
    }
}

fn play_feature_effects(
    mut commands: Commands,
    clips: Res<Effects>,
    mut features: MessageReader<FeatureApplied>,
    checkpoints: Query<&AuthoredCheckpoint>,
    traps: Query<&OneShotTrap>,
) {
    for feature in features.read() {
        let (clip, volume) = if checkpoints.iter().any(|c| c.id == feature.trigger_id) {
            (&clips.checkpoint, 0.32)
        } else if traps.iter().any(|t| t.id == feature.trigger_id) {
            (&clips.trap, 0.35)
        } else {
            continue;
        };
        commands.spawn((
            one_shot("Feature sound effect", clip, volume),
            DespawnOnExit(GameState::Playing),
        ));
    }
}

fn play_goal_jingle(
    mut commands: Commands,
    clips: Res<Effects>,
    mut goals: MessageReader<GoalReached>,
) {
    for _ in goals.read() {
        commands.spawn(one_shot("Goal jingle", &clips.complete, 0.36));
    }
}

// Bevy attaches sinks in PostUpdate. Drop missed cues instead of queuing them
// indefinitely when an asset or the audio device is unavailable.
fn discard_unplayed_effects(mut commands: Commands) {
    commands.despawn_all::<(With<SoundEffect>, Without<AudioSink>)>();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        model::{LevelId, StableObjectId},
        state::GameFlowPlugin,
        world::level::{FeatureId, WorldRect},
    };
    use bevy::{
        asset::AssetPlugin,
        audio::{Decodable, PlaybackMode},
        state::app::StatesPlugin,
    };

    fn effects_app() -> App {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            AssetPlugin::default(),
            StatesPlugin,
            GameFlowPlugin,
        ))
        .init_asset::<AudioSource>()
        .add_message::<AbilityOutcome>()
        .add_message::<FeatureApplied>()
        .add_message::<GoalReached>()
        .add_plugins(SoundEffectsPlugin);
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Playing);
        app.update();

        app
    }

    #[test]
    fn all_eight_clips_decode_to_non_silent_audio() {
        let app = effects_app();
        let clips = app.world().resource::<Effects>();
        for clip in [
            &clips.menu_click,
            &clips.red,
            &clips.blue,
            &clips.reflection,
            &clips.barrier_break,
            &clips.checkpoint,
            &clips.trap,
            &clips.complete,
        ] {
            let path = std::path::Path::new("assets").join(clip.path().unwrap().path());
            let bytes = std::fs::read(&path).unwrap();
            let source = AudioSource {
                bytes: bytes.into(),
            };
            assert!(
                source.decoder().any(|sample| sample != 0.0),
                "Silent clip: {}",
                path.display()
            );
        }
    }

    fn assert_one_shot(world: &mut World, expected: &str, expected_scope: Option<GameState>) {
        // Inspect the queue before Last removes effects without an output device.
        world.run_schedule(Update);
        world.run_schedule(Update);
        let mut players = world.query::<(
            &AudioPlayer,
            &PlaybackSettings,
            Option<&DespawnOnExit<GameState>>,
        )>();
        let (player, settings, scope) = players.single(world).unwrap();
        assert!(matches!(settings.mode, PlaybackMode::Despawn));
        assert_eq!(scope.map(|exit| exit.0), expected_scope);
        assert_eq!(
            player.0.path().unwrap().path(),
            std::path::Path::new(expected)
        );
        world.run_schedule(Last);
        assert_eq!(players.iter(world).count(), 0);
    }

    #[test]
    fn ability_outcomes_queue_the_corresponding_clip_once() {
        let mut app = effects_app();
        let world = app.world_mut();
        for (outcome, path) in [
            (
                AbilityOutcome::Cast(AbilityKind::RedFireball),
                "audio/sfx/Fire 3 - Rpg.ogg",
            ),
            (
                AbilityOutcome::Cast(AbilityKind::BlueFireball),
                "audio/sfx/Soft Magic Spell Cast Whoosh (Fantasy RPG).ogg",
            ),
            (
                AbilityOutcome::Reflected,
                "audio/sfx/Ping Sound Ricochet.ogg",
            ),
            (
                AbilityOutcome::BarrierDestroyed,
                "audio/sfx/Heavy glass break 1.ogg",
            ),
        ] {
            world.write_message(outcome);
            assert_one_shot(world, path, Some(GameState::Playing));
        }
    }

    #[test]
    fn feature_sound_depends_on_trigger_even_for_the_same_feature() {
        let mut app = effects_app();
        let world = app.world_mut();
        let checkpoint = StableObjectId::new(LevelId::new(1), 1);
        let trap = StableObjectId::new(LevelId::new(1), 2);
        let feature_id = FeatureId::new("invert_controls");
        let bounds = WorldRect {
            min: Vec2::ZERO,
            max: Vec2::ONE,
        };
        world.spawn(AuthoredCheckpoint {
            id: checkpoint,
            feature_id: feature_id.clone(),
            bounds,
        });
        world.spawn(OneShotTrap {
            id: trap,
            feature_id: feature_id.clone(),
            bounds,
            consumed: true,
        });
        for (trigger_id, path) in [
            (checkpoint, "audio/sfx/Magic Enchantment.ogg"),
            (trap, "audio/sfx/Power down - Rpg.ogg"),
        ] {
            world.write_message(FeatureApplied {
                trigger_id,
                feature_id: feature_id.clone(),
                world_origin: Vec2::ZERO,
            });
            assert_one_shot(world, path, Some(GameState::Playing));
        }
    }

    #[test]
    fn menu_click_plays_outside_gameplay() {
        let mut app = effects_app();
        let world = app.world_mut();
        world
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Paused);
        world.run_schedule(StateTransition);
        world.trigger(MenuActivated);
        world.flush();
        assert_one_shot(world, "audio/sfx/UI Button Click.ogg", None);
    }

    #[test]
    fn leaving_play_stops_ordinary_effects_but_keeps_the_goal_jingle() {
        let mut app = effects_app();
        let world = app.world_mut();
        world.write_message(AbilityOutcome::Reflected);
        world.write_message(GoalReached);
        world.run_schedule(Update);
        let mut players = world.query::<&AudioPlayer>();
        assert_eq!(players.iter(world).count(), 2);

        world
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Loading);
        world.run_schedule(StateTransition);
        let jingle = players.single(world).unwrap();
        assert_eq!(
            jingle.0.path().unwrap().path(),
            std::path::Path::new("audio/sfx/Complete.ogg")
        );
        world.run_schedule(Last);
        assert_eq!(players.iter(world).count(), 0);
    }
}
