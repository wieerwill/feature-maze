use bevy::{app::AppExit, ecs::system::SystemParam, prelude::*, time::Virtual};

use super::{
    LobbyAssignments,
    devices::{GamepadJoinPresses, PlayerActions},
    mapping::GameplayInput,
    menu::{MenuActions, MenuActivated, MenuCommand},
};
use crate::{
    level_timer::RunTimer,
    state::{GameState, GameplayUpdate, no_pause_pending},
    world::lifecycle::LevelLifecycleConfig,
};

#[derive(Resource, Default, PartialEq, Eq, Debug)]
pub(crate) enum PauseStatus {
    WaitingForGamepad,
    #[default]
    ReleaseControls,
    Ready,
}

#[derive(SystemParam)]
struct PauseControls<'w, 's> {
    app_exit: MessageWriter<'w, AppExit>,
    assignments: ResMut<'w, LobbyAssignments>,
    status: ResMut<'w, PauseStatus>,
    join_presses: GamepadJoinPresses<'w, 's>,
    player_actions: PlayerActions<'w, 's>,
}

impl PauseControls<'_, '_> {
    fn rejoin_gamepads(&mut self) -> bool {
        let mut joined = false;
        for gamepad in self.join_presses.fresh() {
            joined |= self.assignments.join_gamepad(gamepad);
        }
        joined
    }

    fn update_status(&mut self) {
        let joined = self.rejoin_gamepads();
        // A new binding cannot report held controls until the next input evaluation.
        self.status.set_if_neq(if !self.assignments.is_ready() {
            PauseStatus::WaitingForGamepad
        } else if joined || !self.player_actions.all_neutral() {
            PauseStatus::ReleaseControls
        } else {
            PauseStatus::Ready
        });
    }
}

pub(super) struct PausePlugin;

impl Plugin for PausePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PauseStatus>()
            .add_systems(
                Update,
                handle_playing_input
                    .before(GameplayUpdate)
                    .run_if(in_state(GameState::Playing)),
            )
            .add_systems(
                Update,
                handle_paused_input
                    .before(super::devices::rebuild_changed_player_bindings)
                    .run_if(in_state(GameState::Paused)),
            )
            .add_systems(
                Update,
                restart_with_keyboard
                    .after(GameplayUpdate)
                    .run_if(no_pause_pending)
                    .run_if(in_state(GameState::Playing).or_else(in_state(GameState::Complete))),
            )
            .add_systems(OnEnter(GameState::Paused), pause_virtual_time)
            .add_systems(OnExit(GameState::Paused), resume_virtual_time);
    }
}

fn handle_playing_input(
    menu: MenuActions,
    mut next_state: ResMut<NextState<GameState>>,
    assignments: Res<LobbyAssignments>,
    mut input: GameplayInput,
) {
    if !assignments.is_ready() || menu.pressed(MenuCommand::Pause) {
        input.clear_until_neutral();
        GameState::Playing.request_transition(GameState::Paused, &mut next_state);
    }
}

fn restart_with_keyboard(
    menu: MenuActions,
    state: Res<State<GameState>>,
    mut level: ResMut<LevelLifecycleConfig>,
    mut run: ResMut<RunTimer>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if menu.pressed(MenuCommand::Restart) {
        restart_game(*state.get(), &mut level, &mut run, &mut next_state);
    }
}

fn restart_game(
    state: GameState,
    level: &mut LevelLifecycleConfig,
    run: &mut RunTimer,
    next: &mut NextState<GameState>,
) {
    level.reset_to_first_level();
    *run = RunTimer::default();
    state.request_transition(GameState::Loading, next);
}

fn handle_paused_input(
    mut commands: Commands,
    mut menu: MenuActions,
    mut input: GameplayInput,
    mut level: ResMut<LevelLifecycleConfig>,
    mut run: ResMut<RunTimer>,
    mut controls: PauseControls,
    mut next_state: ResMut<NextState<GameState>>,
) {
    let pressed = menu.read();
    if !cfg!(target_arch = "wasm32") && pressed(MenuCommand::Quit) {
        commands.trigger(MenuActivated);
        controls.app_exit.write(AppExit::Success);
        return;
    }

    if pressed(MenuCommand::ReturnToLobby) {
        commands.trigger(MenuActivated);
        GameState::Paused.request_transition(GameState::Lobby, &mut next_state);
        return;
    }

    controls.update_status();
    if *controls.status != PauseStatus::Ready {
        return;
    }
    if pressed(MenuCommand::Restart) || pressed(MenuCommand::RestartFromPause) {
        commands.trigger(MenuActivated);
        restart_game(GameState::Paused, &mut level, &mut run, &mut next_state);
    } else if pressed(MenuCommand::Confirm) {
        commands.trigger(MenuActivated);
        input.clear_until_neutral();
        GameState::Paused.request_transition(GameState::Playing, &mut next_state);
    }
}

fn pause_virtual_time(mut time: ResMut<Time<Virtual>>) {
    time.pause();
}

fn resume_virtual_time(mut time: ResMut<Time<Virtual>>) {
    time.unpause();
}

#[cfg(test)]
mod tests {
    use bevy::app::AppExit;
    use bevy::input::gamepad::{GamepadConnection, GamepadConnectionEvent};
    use bevy::prelude::*;

    use super::PauseStatus;
    use crate::{
        input::{
            ActionEdge, LobbyAssignments, LobbyMode, MappedMovementIntent, RawMovementIntent,
            SemanticAction, SemanticActionBuffer,
            mapping::InputGate,
            menu::{MenuCommand, press_menu_for_test},
            test_support::{connect_gamepad, input_app, set_button},
        },
        model::PlayerId,
        state::GameState,
        world::lifecycle::LevelLifecycleConfig,
    };

    fn paused_input_app() -> App {
        let mut app = input_app();
        app.world_mut()
            .resource_mut::<LobbyAssignments>()
            .select_mode(LobbyMode::TwoKeyboards);
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Paused);
        app.update();
        app
    }

    #[test]
    fn restart_click_loads_the_first_level_with_the_same_players() {
        let mut app = paused_input_app();
        app.world_mut()
            .resource_mut::<LevelLifecycleConfig>()
            .select_destination("level-003.tmx");
        app.world_mut().write_message(MenuCommand::Restart);
        app.update();

        assert!(matches!(
            app.world().resource::<NextState<GameState>>(),
            NextState::Pending(GameState::Loading)
        ));
        let level = app.world().resource::<LevelLifecycleConfig>();
        let first = LevelLifecycleConfig::default();
        assert_eq!(level.asset_path, first.asset_path);
        assert_eq!(level.definition_path, first.definition_path);
        assert!(app.world().resource::<LobbyAssignments>().is_ready());
    }

    #[test]
    fn restart_requires_a_fresh_press_after_releasing_movement() {
        let mut app = paused_input_app();
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.press(KeyCode::KeyW);
        keys.press(KeyCode::KeyR);
        app.world_mut().write_message(MenuCommand::Restart);
        app.update();
        assert_eq!(
            *app.world().resource::<PauseStatus>(),
            PauseStatus::ReleaseControls
        );

        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .release(KeyCode::KeyW);
        app.update();
        assert_eq!(*app.world().resource::<PauseStatus>(), PauseStatus::Ready);
        assert!(matches!(
            app.world().resource::<NextState<GameState>>(),
            NextState::Unchanged
        ));
        app.world_mut().write_message(MenuCommand::Restart);
        app.update();
        assert!(matches!(
            app.world().resource::<NextState<GameState>>(),
            NextState::Pending(GameState::Loading)
        ));
    }

    #[test]
    fn quit_command_while_paused_requests_app_exit() {
        let mut app = paused_input_app();
        press_menu_for_test(app.world_mut(), MenuCommand::Quit);

        app.update();

        assert_eq!(app.should_exit(), Some(AppExit::Success));
    }

    #[test]
    fn quit_click_requests_app_exit() {
        let mut app = paused_input_app();
        app.world_mut().write_message(MenuCommand::Quit);
        app.update();
        assert_eq!(app.should_exit(), Some(AppExit::Success));
    }

    #[test]
    fn confirm_command_resumes_from_pause_when_controls_are_neutral() {
        let mut app = paused_input_app();
        press_menu_for_test(app.world_mut(), MenuCommand::Confirm);

        app.update();

        assert!(matches!(
            *app.world().resource::<NextState<GameState>>(),
            NextState::Pending(GameState::Playing)
        ));
    }

    #[test]
    fn disconnect_beats_restart_and_clears_movement_and_cast_intents() {
        let mut app = input_app();
        let lost = connect_gamepad(&mut app);
        let partner = connect_gamepad(&mut app);
        let world = app.world_mut();
        let mut assignments = world.resource_mut::<LobbyAssignments>();
        assert!(assignments.join_gamepad(lost));
        assert!(assignments.join_gamepad(partner));
        world
            .resource_mut::<LevelLifecycleConfig>()
            .select_destination("level-003.tmx");
        world
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Playing);
        app.update();

        let world = app.world_mut();
        world
            .resource_mut::<RawMovementIntent>()
            .set_for_test(PlayerId::One, Vec2::X);
        world
            .resource_mut::<MappedMovementIntent>()
            .set_for_test(PlayerId::One, Vec2::X);
        world
            .resource_mut::<SemanticActionBuffer>()
            .push(ActionEdge {
                player: PlayerId::One,
                action: SemanticAction::Cast,
            });
        world.entity_mut(lost).remove::<Gamepad>();
        world
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyR);
        app.update();

        let world = app.world_mut();
        assert_eq!(
            world.resource::<LevelLifecycleConfig>().asset_path,
            "levels/level-003.tmx"
        );

        assert!(matches!(
            *world.resource::<NextState<GameState>>(),
            NextState::Pending(GameState::Paused)
        ));
        assert_eq!(
            world.resource::<RawMovementIntent>().get(PlayerId::One),
            Vec2::ZERO
        );
        assert_eq!(
            world.resource::<MappedMovementIntent>().get(PlayerId::One),
            Vec2::ZERO
        );
        assert!(
            world
                .resource_mut::<SemanticActionBuffer>()
                .take_pending()
                .is_empty()
        );
        let assignments = world.resource::<LobbyAssignments>();
        assert_eq!(assignments.binding(PlayerId::One), None);
        assert_eq!(
            assignments.binding(PlayerId::Two),
            Some(crate::input::DeviceBinding::Gamepad(partner))
        );
        assert!(world.resource::<InputGate>().is_blocked());
    }

    #[test]
    fn paused_state_stops_virtual_gameplay_time() {
        let app = paused_input_app();
        assert!(app.world().resource::<Time<Virtual>>().is_paused());
    }

    #[test]
    fn resume_click_requires_rejoin_release_and_fresh_confirmation() {
        let mut app = input_app();
        let lost = connect_gamepad(&mut app);
        let mut assignments = app.world_mut().resource_mut::<LobbyAssignments>();
        assignments.select_mode(LobbyMode::GamepadAndKeyboard);
        assert!(assignments.join_gamepad(lost));
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Playing);
        app.update();
        app.world_mut().write_message(GamepadConnectionEvent::new(
            lost,
            GamepadConnection::Disconnected,
        ));
        app.update();
        app.update();
        assert_eq!(
            *app.world().resource::<PauseStatus>(),
            PauseStatus::WaitingForGamepad
        );
        app.world_mut().write_message(MenuCommand::Confirm);
        app.update();
        let replacement = connect_gamepad(&mut app);
        set_button(&mut app, replacement, GamepadButton::South, 1.);
        app.world_mut().write_message(MenuCommand::Confirm);
        app.update();
        assert_eq!(
            *app.world().resource::<PauseStatus>(),
            PauseStatus::ReleaseControls
        );
        app.world_mut().write_message(MenuCommand::Confirm);
        app.update();
        assert_eq!(
            *app.world().resource::<PauseStatus>(),
            PauseStatus::ReleaseControls
        );
        set_button(&mut app, replacement, GamepadButton::South, 0.);
        app.update();
        app.update();
        assert_eq!(*app.world().resource::<PauseStatus>(), PauseStatus::Ready);
        assert_eq!(
            *app.world().resource::<State<GameState>>().get(),
            GameState::Paused
        );
        app.world_mut().write_message(MenuCommand::Confirm);
        app.update();
        app.update();
        assert_eq!(
            *app.world().resource::<State<GameState>>().get(),
            GameState::Playing
        );
    }
}
