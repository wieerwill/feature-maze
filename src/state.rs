use bevy::prelude::*;

/// Gameplay uses virtual time; menus and transition feedback use real time.
/// Virtual time pauses and scales with gameplay, while real time keeps advancing.
#[derive(States, Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum GameState {
    #[default]
    Lobby,
    Loading,
    Playing,
    Paused,
    Complete,
}

impl GameState {
    pub const fn can_transition_to(self, next: Self) -> bool {
        matches!(
            (self, next),
            (Self::Lobby, Self::Loading)
                | (Self::Loading, Self::Lobby)
                | (Self::Loading, Self::Playing)
                | (Self::Playing, Self::Paused)
                | (Self::Playing, Self::Complete)
                | (Self::Playing | Self::Paused | Self::Complete, Self::Loading)
                | (Self::Paused, Self::Playing)
                | (Self::Paused | Self::Complete, Self::Lobby)
        )
    }

    pub fn request_transition(self, next: Self, pending: &mut NextState<Self>) -> bool {
        if self.can_transition_to(next) {
            pending.set(next);
            true
        } else {
            false
        }
    }
}

#[derive(SystemSet, Clone, Copy, Debug, Eq, Hash, PartialEq)]
/// Ordered gameplay phases: device sampling, input mapping, movement/collision,
/// interactions/triggers, feature application, ability resolution, goal
/// evaluation, then presentation.
pub enum GameplaySet {
    DeviceSampling,
    InputMapping,
    MovementAndCollision,
    InteractionsAndTriggerCollection,
    FeatureApplication,
    AbilityResolution,
    GoalEvaluation,
    Presentation,
}

/// State transitions apply next frame, so a pause request must stop this update too.
#[derive(SystemSet, Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) struct GameplayUpdate;

pub(crate) fn no_pause_pending(next: Res<NextState<GameState>>) -> bool {
    !matches!(*next, NextState::Pending(GameState::Paused))
}

pub struct GameFlowPlugin;

impl Plugin for GameFlowPlugin {
    /// Runs gameplay phases in order and skips the whole chain as soon as a pause is pending.
    fn build(&self, app: &mut App) {
        app.init_state::<GameState>()
            .configure_sets(
                Update,
                GameplayUpdate
                    .run_if(in_state(GameState::Playing))
                    .run_if(no_pause_pending),
            )
            .configure_sets(
                Update,
                (
                    GameplaySet::DeviceSampling,
                    GameplaySet::InputMapping,
                    GameplaySet::MovementAndCollision,
                    GameplaySet::InteractionsAndTriggerCollection,
                    GameplaySet::FeatureApplication,
                    GameplaySet::AbilityResolution,
                    GameplaySet::GoalEvaluation,
                    GameplaySet::Presentation,
                )
                    .chain()
                    .in_set(GameplayUpdate),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::state::app::StatesPlugin;

    #[derive(Resource, Default)]
    struct RunLog(Vec<GameplaySet>);

    fn log_device_sampling(mut log: ResMut<RunLog>) {
        log.0.push(GameplaySet::DeviceSampling);
    }

    fn log_input_mapping(mut log: ResMut<RunLog>) {
        log.0.push(GameplaySet::InputMapping);
    }

    fn log_movement(mut log: ResMut<RunLog>) {
        log.0.push(GameplaySet::MovementAndCollision);
    }

    fn log_interactions(mut log: ResMut<RunLog>) {
        log.0.push(GameplaySet::InteractionsAndTriggerCollection);
    }

    fn log_feature_application(mut log: ResMut<RunLog>) {
        log.0.push(GameplaySet::FeatureApplication);
    }

    fn log_ability_resolution(mut log: ResMut<RunLog>) {
        log.0.push(GameplaySet::AbilityResolution);
    }

    fn log_goal_evaluation(mut log: ResMut<RunLog>) {
        log.0.push(GameplaySet::GoalEvaluation);
    }

    fn log_presentation(mut log: ResMut<RunLog>) {
        log.0.push(GameplaySet::Presentation);
    }

    fn test_app() -> App {
        let mut app = App::new();
        app.add_plugins(StatesPlugin)
            .add_plugins(GameFlowPlugin)
            .init_resource::<RunLog>()
            .add_systems(
                Update,
                (
                    log_device_sampling.in_set(GameplaySet::DeviceSampling),
                    log_input_mapping.in_set(GameplaySet::InputMapping),
                    log_movement.in_set(GameplaySet::MovementAndCollision),
                    log_interactions.in_set(GameplaySet::InteractionsAndTriggerCollection),
                    log_feature_application.in_set(GameplaySet::FeatureApplication),
                    log_ability_resolution.in_set(GameplaySet::AbilityResolution),
                    log_goal_evaluation.in_set(GameplaySet::GoalEvaluation),
                    log_presentation.in_set(GameplaySet::Presentation),
                ),
            );
        app
    }

    #[test]
    fn game_states_have_explicit_allowed_transitions() {
        assert!(GameState::Lobby.can_transition_to(GameState::Loading));
        assert!(GameState::Loading.can_transition_to(GameState::Playing));
        assert!(GameState::Playing.can_transition_to(GameState::Paused));
        assert!(GameState::Paused.can_transition_to(GameState::Playing));
        assert!(GameState::Playing.can_transition_to(GameState::Complete));
        assert!(GameState::Playing.can_transition_to(GameState::Loading));
        assert!(GameState::Paused.can_transition_to(GameState::Loading));
        assert!(GameState::Complete.can_transition_to(GameState::Loading));
        assert!(GameState::Complete.can_transition_to(GameState::Lobby));
        assert!(GameState::Paused.can_transition_to(GameState::Lobby));
        assert!(!GameState::Lobby.can_transition_to(GameState::Playing));
        assert!(!GameState::Paused.can_transition_to(GameState::Complete));
    }

    #[test]
    fn pause_requested_before_sampling_skips_every_gameplay_phase() {
        let mut app = test_app();
        app.add_systems(
            Update,
            (|mut next: ResMut<NextState<GameState>>| {
                next.set(GameState::Paused);
            })
            .before(GameplayUpdate),
        );
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Playing);
        app.update();
        assert_eq!(
            *app.world().resource::<State<GameState>>().get(),
            GameState::Playing
        );
        assert!(app.world().resource::<RunLog>().0.is_empty());
    }

    #[test]
    fn gameplay_sets_run_only_while_playing_and_in_order() {
        let expected = [
            GameplaySet::DeviceSampling,
            GameplaySet::InputMapping,
            GameplaySet::MovementAndCollision,
            GameplaySet::InteractionsAndTriggerCollection,
            GameplaySet::FeatureApplication,
            GameplaySet::AbilityResolution,
            GameplaySet::GoalEvaluation,
            GameplaySet::Presentation,
        ];
        let mut app = test_app();

        app.update();
        assert!(app.world().resource::<RunLog>().0.is_empty());

        assert!(GameState::Lobby.request_transition(
            GameState::Loading,
            &mut app.world_mut().resource_mut::<NextState<GameState>>(),
        ));
        app.update();
        assert!(app.world().resource::<RunLog>().0.is_empty());

        assert!(GameState::Loading.request_transition(
            GameState::Playing,
            &mut app.world_mut().resource_mut::<NextState<GameState>>(),
        ));
        app.update();
        assert_eq!(app.world().resource::<RunLog>().0, expected);

        app.world_mut().resource_mut::<RunLog>().0.clear();
        assert!(GameState::Playing.request_transition(
            GameState::Paused,
            &mut app.world_mut().resource_mut::<NextState<GameState>>(),
        ));
        app.update();
        assert!(app.world().resource::<RunLog>().0.is_empty());
    }
}
