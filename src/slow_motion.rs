use bevy::{
    prelude::*,
    time::{Real, Virtual},
};

use crate::{
    features::{FeatureApplied, FeatureTransactionSet},
    model::GameTuning,
};

#[derive(Resource, Default)]
struct SlowMotionClock {
    remaining_real_seconds: f32,
}

pub struct SlowMotionPlugin;

impl Plugin for SlowMotionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SlowMotionClock>()
            .add_systems(
                Update,
                update_slow_motion_clock.after(FeatureTransactionSet::Apply),
            )
            .add_systems(
                OnEnter(crate::state::GameState::Loading),
                reset_slow_motion_clock,
            );
    }
}

fn reset_slow_motion_clock(
    mut clock: ResMut<SlowMotionClock>,
    mut virtual_time: ResMut<Time<Virtual>>,
) {
    clock.remaining_real_seconds = 0.0;
    virtual_time.set_relative_speed(1.0);
}

fn update_slow_motion_clock(
    mut applied: MessageReader<FeatureApplied>,
    real_time: Res<Time<Real>>,
    tuning: Res<GameTuning>,
    mut clock: ResMut<SlowMotionClock>,
    mut virtual_time: ResMut<Time<Virtual>>,
) {
    if applied.read().count() > 0 {
        clock.remaining_real_seconds = tuning.slow_motion_real_seconds.max(0.0);
    } else {
        clock.remaining_real_seconds =
            (clock.remaining_real_seconds - real_time.delta_secs()).max(0.0);
    }

    let speed = if clock.remaining_real_seconds > 0.0 {
        tuning.slow_motion_scale
    } else {
        1.0
    };
    virtual_time.set_relative_speed(speed);
}

#[cfg(test)]
mod tests {
    use super::{SlowMotionClock, update_slow_motion_clock};
    use crate::{
        features::{FeatureApplied, FeatureTransactionSet},
        model::{GameTuning, LevelId, StableObjectId},
        world::level::FeatureId,
    };
    use bevy::{
        prelude::*,
        time::{Real, Virtual},
    };
    use std::time::Duration;

    #[derive(Resource, Default)]
    struct TestFrameDelta(Duration);

    #[derive(Resource, Default)]
    struct EmitFeature(bool);

    fn advance_test_real_time(frame_delta: Res<TestFrameDelta>, mut real_time: ResMut<Time<Real>>) {
        real_time.advance_by(frame_delta.0);
    }

    fn emit_feature(mut signal: ResMut<EmitFeature>, mut applied: MessageWriter<FeatureApplied>) {
        if std::mem::take(&mut signal.0) {
            applied.write(FeatureApplied {
                trigger_id: StableObjectId::new(LevelId::new(1), 1),
                feature_id: FeatureId::new("swap_abilities"),
                world_origin: Vec2::ZERO,
            });
        }
    }

    fn test_app() -> App {
        let mut app = App::new();
        app.insert_resource(GameTuning::default())
            .insert_resource(Time::<Real>::default())
            .insert_resource(Time::<Virtual>::default())
            .init_resource::<SlowMotionClock>()
            .init_resource::<TestFrameDelta>()
            .init_resource::<EmitFeature>()
            .add_message::<FeatureApplied>()
            .add_systems(
                Update,
                (
                    advance_test_real_time,
                    emit_feature.in_set(FeatureTransactionSet::Apply),
                    update_slow_motion_clock.after(FeatureTransactionSet::Apply),
                )
                    .chain(),
            );
        app
    }

    #[test]
    fn loading_reset_restores_normal_game_speed_and_clears_timer() {
        let mut virtual_time = Time::<Virtual>::default();
        virtual_time.set_relative_speed(0.35);
        let mut app = App::new();
        app.insert_resource(virtual_time)
            .insert_resource(SlowMotionClock {
                remaining_real_seconds: 0.4,
            })
            .add_systems(Update, super::reset_slow_motion_clock);

        app.update();

        assert_eq!(
            app.world()
                .resource::<SlowMotionClock>()
                .remaining_real_seconds,
            0.0
        );
        assert_eq!(
            app.world().resource::<Time<Virtual>>().relative_speed(),
            1.0
        );
    }

    fn update(app: &mut App, delta: Duration, emit_feature: bool) {
        app.world_mut().resource_mut::<TestFrameDelta>().0 = delta;
        app.world_mut().resource_mut::<EmitFeature>().0 = emit_feature;
        app.update();
    }

    #[test]
    fn successful_feature_slows_virtual_time_for_the_configured_real_duration() {
        let mut app = test_app();
        update(&mut app, Duration::from_millis(100), true);

        assert_eq!(
            app.world().resource::<Time<Virtual>>().relative_speed(),
            0.35
        );
        assert_eq!(
            app.world()
                .resource::<SlowMotionClock>()
                .remaining_real_seconds,
            0.6
        );

        update(&mut app, Duration::from_millis(250), false);
        assert_eq!(
            app.world().resource::<Time<Virtual>>().relative_speed(),
            0.35
        );
        update(&mut app, Duration::from_millis(400), false);
        assert_eq!(
            app.world().resource::<Time<Virtual>>().relative_speed(),
            1.0
        );
        assert_eq!(
            app.world()
                .resource::<SlowMotionClock>()
                .remaining_real_seconds,
            0.0
        );
    }

    #[test]
    fn overlapping_features_refresh_duration_without_compounding_scale() {
        let mut app = test_app();
        update(&mut app, Duration::from_millis(50), true);
        update(&mut app, Duration::from_millis(300), false);
        update(&mut app, Duration::from_millis(100), true);

        assert_eq!(
            app.world().resource::<Time<Virtual>>().relative_speed(),
            0.35
        );
        assert_eq!(
            app.world()
                .resource::<SlowMotionClock>()
                .remaining_real_seconds,
            0.6
        );

        update(&mut app, Duration::from_millis(601), false);
        assert_eq!(
            app.world().resource::<Time<Virtual>>().relative_speed(),
            1.0
        );
    }

    #[test]
    fn pause_remains_in_effect_and_real_time_expires_slow_motion() {
        let mut app = test_app();
        app.world_mut().resource_mut::<Time<Virtual>>().pause();
        update(&mut app, Duration::from_millis(100), true);

        let virtual_time = app.world().resource::<Time<Virtual>>();
        assert!(virtual_time.is_paused());
        assert_eq!(virtual_time.relative_speed(), 0.35);

        update(&mut app, Duration::from_millis(700), false);
        let virtual_time = app.world().resource::<Time<Virtual>>();
        assert!(virtual_time.is_paused());
        assert_eq!(virtual_time.relative_speed(), 1.0);

        app.world_mut().resource_mut::<Time<Virtual>>().unpause();
        assert_eq!(
            app.world().resource::<Time<Virtual>>().relative_speed(),
            1.0
        );
    }
}
