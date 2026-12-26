use std::time::Duration;

use bevy::{prelude::*, time::Real};

use crate::{
    state::{GameState, GameplaySet},
    world::lifecycle::LevelLifecycleConfig,
};

#[derive(Resource, Default, Debug, PartialEq, Eq)]
pub(crate) struct RunTimer {
    pub elapsed: Duration,
    pub ranked: bool,
}

impl RunTimer {
    /// Captures ranking eligibility from the starting map before progression changes it.
    pub(crate) fn starting_at(level: &LevelLifecycleConfig) -> Self {
        Self {
            elapsed: Duration::ZERO,
            ranked: level.is_first_level(),
        }
    }
}

#[derive(Resource, Default, Debug, PartialEq)]
pub struct LevelTimer {
    remaining_seconds: Option<f32>,
}

impl LevelTimer {
    pub fn start(&mut self, limit_seconds: Option<u32>) {
        self.remaining_seconds = limit_seconds.map(|seconds| seconds as f32);
    }

    pub fn remaining_seconds(&self) -> Option<f32> {
        self.remaining_seconds
    }

    /// Returns true only on the tick that reaches zero.
    fn tick(&mut self, delta_seconds: f32) -> bool {
        let Some(remaining) = self.remaining_seconds.as_mut() else {
            return false;
        };
        if *remaining <= 0.0 {
            return false;
        }
        *remaining = (*remaining - delta_seconds).max(0.0);
        *remaining == 0.0
    }
}

pub struct LevelTimerPlugin;

impl Plugin for LevelTimerPlugin {
    /// Starts the run clock at lobby departure so retries and level changes preserve the total.
    fn build(&self, app: &mut App) {
        app.init_resource::<LevelTimer>()
            .init_resource::<RunTimer>()
            .add_systems(OnEnter(GameState::Lobby), reset_run_timer)
            .add_systems(
                OnTransition {
                    exited: GameState::Lobby,
                    entered: GameState::Loading,
                },
                start_run_timer,
            )
            .add_systems(Update, tick_timers.in_set(GameplaySet::AbilityResolution));
    }
}

/// Uses the lobby's selected level, which may skip Level 1 for a practice run.
fn start_run_timer(mut run: ResMut<RunTimer>, level: Res<LevelLifecycleConfig>) {
    *run = RunTimer::starting_at(&level);
}

fn reset_run_timer(mut run: ResMut<RunTimer>) {
    *run = RunTimer::default();
}

// Both clocks use real time during play, including slow motion. Goal evaluation
// runs later, so reaching the goal on the same frame wins over expiry.
fn tick_timers(
    real_time: Res<Time<Real>>,
    mut timer: ResMut<LevelTimer>,
    mut run: ResMut<RunTimer>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    run.elapsed += real_time.delta();
    if timer.tick(real_time.delta_secs()) {
        GameState::Playing.request_transition(GameState::Loading, &mut next_state);
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::{prelude::*, state::app::StatesPlugin, time::Real};

    use super::{LevelTimer, LevelTimerPlugin, RunTimer};
    use crate::state::{GameFlowPlugin, GameState};

    #[test]
    fn only_a_level_one_start_is_ranked_across_loads() {
        use crate::world::lifecycle::LevelLifecycleConfig;
        for (start, ranked) in [
            ("level-001.tmx", true),
            ("./level-001.tmx", true),
            ("level-004.tmx", false),
        ] {
            let mut app = App::new();
            let mut config = LevelLifecycleConfig::default();
            config.select_destination(start);
            app.add_plugins((StatesPlugin, GameFlowPlugin, LevelTimerPlugin))
                .insert_resource(config)
                .init_resource::<Time<Real>>();
            app.update();
            for state in [GameState::Loading, GameState::Playing, GameState::Loading] {
                app.world_mut()
                    .resource_mut::<NextState<GameState>>()
                    .set(state);
                app.update();
                assert_eq!(app.world().resource::<RunTimer>().ranked, ranked);
                app.world_mut()
                    .resource_mut::<LevelLifecycleConfig>()
                    .select_destination("level-004.tmx");
            }
        }
    }

    #[test]
    fn timer_counts_down_and_reports_expiry_once() {
        let mut timer = LevelTimer::default();
        timer.start(Some(2));

        assert!(!timer.tick(1.5));
        assert_eq!(timer.remaining_seconds(), Some(0.5));
        assert!(timer.tick(1.0));
        assert_eq!(timer.remaining_seconds(), Some(0.0));
        assert!(!timer.tick(1.0));
    }

    #[test]
    fn untimed_level_never_expires() {
        let mut timer = LevelTimer::default();
        timer.start(None);

        assert!(!timer.tick(1000.0));
        assert_eq!(timer.remaining_seconds(), None);
    }

    #[test]
    fn run_counts_only_playing_time_across_expiry_retry_and_level_change() {
        let mut app = App::new();
        app.add_plugins((StatesPlugin, GameFlowPlugin, LevelTimerPlugin))
            .init_resource::<Time<Real>>();
        app.update();
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Playing);
        app.world_mut().resource_mut::<LevelTimer>().start(Some(1));

        app.world_mut()
            .resource_mut::<Time<Real>>()
            .advance_by(Duration::from_millis(500));
        app.update();
        assert!(matches!(
            app.world().resource::<NextState<GameState>>(),
            NextState::Unchanged
        ));

        app.world_mut()
            .resource_mut::<Time<Real>>()
            .advance_by(Duration::from_millis(600));
        app.update();
        assert!(matches!(
            app.world().resource::<NextState<GameState>>(),
            NextState::Pending(GameState::Loading)
        ));
        app.update();
        assert_eq!(
            app.world().resource::<RunTimer>().elapsed,
            Duration::from_millis(1100)
        );

        // Simulate a retry, followed by an untimed level.
        app.world_mut().resource_mut::<LevelTimer>().start(Some(60));
        for (state, elapsed_ms) in [
            (GameState::Playing, 1700),
            (GameState::Paused, 1700),
            (GameState::Playing, 2300),
            (GameState::Loading, 2300),
            (GameState::Playing, 2900),
            (GameState::Complete, 2900),
            (GameState::Lobby, 0),
        ] {
            if state == GameState::Loading {
                app.world_mut().resource_mut::<LevelTimer>().start(None);
            }
            app.world_mut()
                .resource_mut::<NextState<GameState>>()
                .set(state);
            app.world_mut()
                .resource_mut::<Time<Real>>()
                .advance_by(Duration::from_millis(600));
            app.update();
            assert_eq!(
                app.world().resource::<RunTimer>().elapsed,
                Duration::from_millis(elapsed_ms),
                "{state:?}"
            );
        }
    }
}
