use super::{
    LobbyAssignments, LobbyMode,
    devices::{GamepadJoinPresses, PlayerActions},
};
use crate::{
    level_timer::RunTimer,
    state::{GameState, GameplayUpdate, no_pause_pending},
    world::lifecycle::LevelLifecycleConfig,
};
use bevy::{ecs::system::SystemParam, prelude::*};
use bevy_enhanced_input::prelude::*;

/// Emitted only after the active menu accepts a button or shortcut.
#[derive(Event)]
pub(crate) struct MenuActivated;

/// Menu commands shared by both players.
#[derive(Component, Message, Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum MenuCommand {
    SelectMode(LobbyMode),
    Confirm,
    Credits,
    Back,
    Pause,
    Restart,
    GamepadRestart,
    ReturnToLobby,
    Quit,
    EditName,
    NameKey(usize),
    SaveScore,
}

/// Single context reading the keyboard and every connected gamepad.
#[derive(Component)]
pub(super) struct MenuControls;

#[derive(InputAction)]
#[action_output(bool)]
pub(super) struct SelectTwoGamepads;

#[derive(InputAction)]
#[action_output(bool)]
pub(super) struct SelectGamepadAndKeyboard;

#[derive(InputAction)]
#[action_output(bool)]
pub(super) struct SelectTwoKeyboards;

#[derive(InputAction)]
#[action_output(bool)]
pub(super) struct Confirm;

#[derive(InputAction)]
#[action_output(bool)]
struct ShowCredits;

#[derive(InputAction)]
#[action_output(bool)]
struct CloseCredits;

#[derive(InputAction)]
#[action_output(bool)]
pub(super) struct PauseGame;

#[derive(InputAction)]
#[action_output(bool)]
struct RestartGame;

#[derive(InputAction)]
#[action_output(bool)]
struct ReturnToLobby;

#[derive(InputAction)]
#[action_output(bool)]
pub(super) struct QuitGame;

pub(super) fn input_plugin(app: &mut App) {
    app.add_input_context::<MenuControls>()
        .add_systems(Startup, spawn_menu_controls)
        .init_resource::<RunReadiness>()
        .add_systems(
            Update,
            restart_with_keyboard
                .after(GameplayUpdate)
                .run_if(no_pause_pending)
                .run_if(in_state(GameState::Playing)),
        );
}

/// Shares shortcuts across devices. The active game state decides which commands to accept.
fn spawn_menu_controls(mut commands: Commands) {
    let context = commands
        .spawn((Name::new("Menu controls"), MenuControls, GamepadDevice::Any))
        .id();
    spawn_command::<SelectTwoGamepads>(
        &mut commands,
        context,
        MenuCommand::SelectMode(LobbyMode::TwoGamepads),
        KeyCode::Digit1,
        GamepadButton::DPadLeft,
    );
    spawn_command::<SelectGamepadAndKeyboard>(
        &mut commands,
        context,
        MenuCommand::SelectMode(LobbyMode::GamepadAndKeyboard),
        KeyCode::Digit2,
        GamepadButton::DPadUp,
    );
    spawn_command::<SelectTwoKeyboards>(
        &mut commands,
        context,
        MenuCommand::SelectMode(LobbyMode::TwoKeyboards),
        KeyCode::Digit3,
        GamepadButton::DPadRight,
    );
    spawn_command::<Confirm>(
        &mut commands,
        context,
        MenuCommand::Confirm,
        KeyCode::Space,
        GamepadButton::Start,
    );
    spawn_command::<ShowCredits>(
        &mut commands,
        context,
        MenuCommand::Credits,
        KeyCode::KeyC,
        GamepadButton::North,
    );
    spawn_command::<CloseCredits>(
        &mut commands,
        context,
        MenuCommand::Back,
        KeyCode::Escape,
        GamepadButton::East,
    );
    spawn_command::<PauseGame>(
        &mut commands,
        context,
        MenuCommand::Pause,
        KeyCode::Escape,
        GamepadButton::Start,
    );
    // Only the keyboard shortcut can restart during active play.
    for (command, binding) in [
        (MenuCommand::Restart, Binding::from(KeyCode::KeyR)),
        (MenuCommand::GamepadRestart, GamepadButton::West.into()),
    ] {
        spawn_bound_command::<RestartGame>(&mut commands, context, command, [binding]);
    }
    spawn_command::<ReturnToLobby>(
        &mut commands,
        context,
        MenuCommand::ReturnToLobby,
        KeyCode::KeyL,
        GamepadButton::East,
    );
    spawn_command::<QuitGame>(
        &mut commands,
        context,
        MenuCommand::Quit,
        KeyCode::Escape,
        GamepadButton::Select,
    );
}

fn spawn_command<A: InputAction>(
    commands: &mut Commands,
    context: Entity,
    command: MenuCommand,
    key: KeyCode,
    button: GamepadButton,
) {
    spawn_bound_command::<A>(commands, context, command, [key.into(), button.into()]);
}

fn spawn_bound_command<A: InputAction>(
    commands: &mut Commands,
    context: Entity,
    command: MenuCommand,
    bindings: impl IntoIterator<Item = Binding>,
) {
    let action = commands
        .spawn((
            ActionOf::<MenuControls>::new(context),
            Action::<A>::new(),
            command,
        ))
        .id();
    for binding in bindings {
        commands.spawn((BindingOf(action), binding));
    }
}

/// Fresh presses of menu commands on the latest input evaluation.
#[derive(SystemParam)]
pub(super) struct MenuActions<'w, 's> {
    commands: Query<'w, 's, (&'static MenuCommand, &'static ActionEvents)>,
    clicks: MessageReader<'w, 's, MenuCommand>,
}

impl MenuActions<'_, '_> {
    /// Combines the latest click with fresh shortcuts for menus that treat them alike.
    pub(super) fn read(&mut self) -> impl Fn(MenuCommand) -> bool + '_ {
        let click = self.take_latest_click();
        move |command| click == Some(command) || self.pressed(command)
    }

    /// Consumes all unread clicks and returns the last, even when typing suppresses shortcuts.
    pub(super) fn take_latest_click(&mut self) -> Option<MenuCommand> {
        self.clicks.read().last().copied()
    }

    pub(super) fn pressed(&self, command: MenuCommand) -> bool {
        self.commands.iter().any(|(candidate, events)| {
            *candidate == command && events.contains(ActionEvents::START)
        })
    }
}

#[derive(Resource, Default, PartialEq, Eq, Debug)]
pub(crate) enum RunReadiness {
    WaitingForGamepad,
    #[default]
    ReleaseControls,
    Ready,
}

#[derive(SystemParam)]
pub(super) struct RunControls<'w, 's> {
    assignments: ResMut<'w, LobbyAssignments>,
    status: ResMut<'w, RunReadiness>,
    join_presses: GamepadJoinPresses<'w, 's>,
    player_actions: PlayerActions<'w, 's>,
}

impl RunControls<'_, '_> {
    /// Reports whether both players were connected and neutral at the last status update.
    pub(super) fn is_ready(&self) -> bool {
        *self.status == RunReadiness::Ready
    }

    /// A South press used to rejoin must not also select a key in the name editor.
    pub(super) fn refresh(&mut self) -> bool {
        let joined = self.join_presses.apply(&mut self.assignments);
        // A new binding cannot report held controls until the next input evaluation.
        self.status.set_if_neq(if !self.assignments.is_ready() {
            RunReadiness::WaitingForGamepad
        } else if joined || !self.player_actions.all_neutral() {
            RunReadiness::ReleaseControls
        } else {
            RunReadiness::Ready
        });
        joined
    }
}

#[derive(SystemParam)]
pub(super) struct RunNavigation<'w> {
    pub state: Res<'w, State<GameState>>,
    next: ResMut<'w, NextState<GameState>>,
    level: ResMut<'w, LevelLifecycleConfig>,
    run: ResMut<'w, RunTimer>,
    exits: MessageWriter<'w, AppExit>,
}

impl RunNavigation<'_> {
    pub(super) fn transition(&mut self, to: GameState) {
        self.state.get().request_transition(to, &mut self.next);
    }

    /// Leaving the run is always available, even with a missing controller.
    pub(super) fn try_exit(&mut self, pressed: impl Fn(MenuCommand) -> bool) -> bool {
        if !cfg!(target_arch = "wasm32") && pressed(MenuCommand::Quit) {
            self.exits.write(AppExit::Success);
        } else if pressed(MenuCommand::ReturnToLobby) {
            self.transition(GameState::Lobby);
        } else {
            return false;
        }
        true
    }

    pub(super) fn try_restart(
        &mut self,
        controls: &RunControls,
        pressed: impl Fn(MenuCommand) -> bool,
    ) -> bool {
        if controls.is_ready()
            && (pressed(MenuCommand::Restart) || pressed(MenuCommand::GamepadRestart))
        {
            self.restart();
            return true;
        }
        false
    }

    fn restart(&mut self) {
        self.level.reset_to_first_level();
        *self.run = RunTimer::starting_at(&self.level);
        self.transition(GameState::Loading);
    }
}

fn restart_with_keyboard(menu: MenuActions, mut navigation: RunNavigation) {
    if menu.pressed(MenuCommand::Restart) {
        navigation.restart();
    }
}

#[cfg(test)]
pub(super) fn press_menu_for_test(world: &mut World, command: MenuCommand) {
    world.spawn((command, ActionEvents::START));
}

#[cfg(test)]
mod tests {
    use bevy::prelude::*;

    use super::{MenuActions, MenuCommand, RunReadiness};
    use crate::{
        input::{
            DeviceBinding, LobbyAssignments, LobbyMode,
            test_support::{connect_gamepad, input_app, set_button},
        },
        level_timer::RunTimer,
        model::PlayerId,
        state::GameState,
        world::lifecycle::LevelLifecycleConfig,
    };

    fn pressed(app: &mut App, command: MenuCommand) -> bool {
        let id = app
            .world_mut()
            .register_system(move |menu: MenuActions| menu.pressed(command));
        app.world_mut().run_system(id).unwrap()
    }

    fn press_key(app: &mut App, key: KeyCode) {
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(key);
        app.update();
    }

    fn release_key(app: &mut App, key: KeyCode) {
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .release(key);
        app.update();
    }

    #[test]
    fn only_accepted_menu_actions_request_feedback_once() {
        #[derive(Resource, Default)]
        struct Activations(u32);

        let mut app = input_app();
        app.init_resource::<Activations>().add_observer(
            |_: On<super::MenuActivated>, mut count: ResMut<Activations>| count.0 += 1,
        );
        let count = |app: &App| app.world().resource::<Activations>().0;
        app.world_mut().write_message(MenuCommand::Confirm);
        app.update();
        assert_eq!(count(&app), 0);

        app.world_mut().write_message(MenuCommand::Credits);
        press_key(&mut app, KeyCode::KeyC);
        app.update();
        assert_eq!(count(&app), 1);
        press_key(&mut app, KeyCode::Escape);
        assert_eq!(count(&app), 2);

        app.world_mut()
            .resource_mut::<LobbyAssignments>()
            .select_mode(LobbyMode::TwoKeyboards);
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Paused);
        release_key(&mut app, KeyCode::Escape);
        press_key(&mut app, KeyCode::KeyW);
        app.world_mut().write_message(MenuCommand::Confirm);
        app.update();
        assert_eq!(count(&app), 2);
        release_key(&mut app, KeyCode::KeyW);
        app.world_mut().write_message(MenuCommand::Confirm);
        app.update();
        assert_eq!(count(&app), 3);
    }

    #[test]
    fn keyboard_keys_trigger_each_menu_command_once_per_press() {
        let cases = [
            (
                KeyCode::Digit1,
                vec![MenuCommand::SelectMode(LobbyMode::TwoGamepads)],
            ),
            (
                KeyCode::Digit2,
                vec![MenuCommand::SelectMode(LobbyMode::GamepadAndKeyboard)],
            ),
            (
                KeyCode::Digit3,
                vec![MenuCommand::SelectMode(LobbyMode::TwoKeyboards)],
            ),
            (KeyCode::Space, vec![MenuCommand::Confirm]),
            (KeyCode::KeyR, vec![MenuCommand::Restart]),
            (KeyCode::KeyL, vec![MenuCommand::ReturnToLobby]),
            (KeyCode::KeyC, vec![MenuCommand::Credits]),
            (
                KeyCode::Escape,
                vec![MenuCommand::Pause, MenuCommand::Quit, MenuCommand::Back],
            ),
        ];
        for (key, expected) in cases {
            let mut app = input_app();
            press_key(&mut app, key);
            for command in &expected {
                assert!(
                    pressed(&mut app, *command),
                    "{key:?} should fire {command:?}"
                );
            }
            app.update();
            for command in &expected {
                assert!(
                    !pressed(&mut app, *command),
                    "{key:?} must not repeat while held"
                );
            }
            release_key(&mut app, key);
            press_key(&mut app, key);
            assert!(
                pressed(&mut app, expected[0]),
                "{key:?} fires again after release"
            );
        }
    }

    #[test]
    fn gamepad_buttons_trigger_each_menu_command() {
        let cases = [
            (
                GamepadButton::DPadLeft,
                vec![MenuCommand::SelectMode(LobbyMode::TwoGamepads)],
            ),
            (
                GamepadButton::DPadUp,
                vec![MenuCommand::SelectMode(LobbyMode::GamepadAndKeyboard)],
            ),
            (
                GamepadButton::DPadRight,
                vec![MenuCommand::SelectMode(LobbyMode::TwoKeyboards)],
            ),
            (
                GamepadButton::Start,
                vec![MenuCommand::Confirm, MenuCommand::Pause],
            ),
            (GamepadButton::Select, vec![MenuCommand::Quit]),
            (GamepadButton::West, vec![MenuCommand::GamepadRestart]),
            (GamepadButton::North, vec![MenuCommand::Credits]),
            (
                GamepadButton::East,
                vec![MenuCommand::Back, MenuCommand::ReturnToLobby],
            ),
        ];
        for (button, expected) in cases {
            let mut app = input_app();
            let gamepad = connect_gamepad(&mut app);
            set_button(&mut app, gamepad, button, 1.0);
            app.update();
            for command in &expected {
                assert!(
                    pressed(&mut app, *command),
                    "{button:?} should fire {command:?}"
                );
            }
            app.update();
            for command in &expected {
                assert!(
                    !pressed(&mut app, *command),
                    "{button:?} must not repeat while held"
                );
            }
        }
    }

    #[test]
    fn both_gamepads_can_join_and_start_in_one_frame() {
        let mut app = input_app();
        let mut pads = [connect_gamepad(&mut app), connect_gamepad(&mut app)];
        pads.sort();
        for pad in pads.into_iter().rev() {
            set_button(&mut app, pad, GamepadButton::South, 1.);
        }
        set_button(&mut app, pads[0], GamepadButton::Start, 1.);
        app.update();

        let lobby = app.world().resource::<LobbyAssignments>();
        assert_eq!(
            lobby.binding(PlayerId::One),
            Some(DeviceBinding::Gamepad(pads[0]))
        );
        assert_eq!(
            lobby.binding(PlayerId::Two),
            Some(DeviceBinding::Gamepad(pads[1]))
        );
        assert!(matches!(
            app.world().resource::<NextState<GameState>>(),
            NextState::Pending(GameState::Loading)
        ));
    }

    #[test]
    fn a_gamepad_alone_can_select_a_mode_join_and_start_the_game() {
        let mut app = input_app();
        let gamepad = connect_gamepad(&mut app);

        set_button(&mut app, gamepad, GamepadButton::DPadUp, 1.0);
        app.update();
        assert_eq!(
            app.world().resource::<LobbyAssignments>().mode,
            Some(LobbyMode::GamepadAndKeyboard)
        );

        set_button(&mut app, gamepad, GamepadButton::DPadUp, 0.0);
        set_button(&mut app, gamepad, GamepadButton::South, 1.0);
        app.update();
        {
            let lobby = app.world().resource::<LobbyAssignments>();
            assert_eq!(
                lobby.binding(PlayerId::One),
                Some(DeviceBinding::Gamepad(gamepad))
            );
            assert!(lobby.is_ready());
        }

        set_button(&mut app, gamepad, GamepadButton::South, 0.0);
        set_button(&mut app, gamepad, GamepadButton::Start, 1.0);
        app.update();
        assert!(matches!(
            *app.world().resource::<NextState<GameState>>(),
            NextState::Pending(GameState::Loading)
        ));
    }

    #[test]
    fn credits_block_setup_and_escape_closes_before_quitting() {
        use crate::input::CreditsOpen;
        let mut app = input_app();
        press_key(&mut app, KeyCode::KeyC);
        assert!(app.world().resource::<CreditsOpen>().0);
        press_key(&mut app, KeyCode::Digit3);
        assert_eq!(
            app.world().resource::<LobbyAssignments>().mode,
            Some(LobbyMode::TwoGamepads)
        );
        press_key(&mut app, KeyCode::Escape);
        assert!(!app.world().resource::<CreditsOpen>().0);
        assert!(app.should_exit().is_none());
        release_key(&mut app, KeyCode::Escape);
        press_key(&mut app, KeyCode::Escape);
        assert_eq!(app.should_exit(), Some(AppExit::Success));
    }

    #[test]
    fn ready_lobby_ignores_enter_and_starts_on_space() {
        let mut app = input_app();
        press_key(&mut app, KeyCode::Digit3);
        assert!(app.world().resource::<LobbyAssignments>().is_ready());
        press_key(&mut app, KeyCode::Enter);
        assert!(matches!(
            *app.world().resource::<NextState<GameState>>(),
            NextState::Unchanged
        ));
        press_key(&mut app, KeyCode::Space);
        assert!(matches!(
            *app.world().resource::<NextState<GameState>>(),
            NextState::Pending(GameState::Loading)
        ));
    }

    #[test]
    fn mouse_commands_obey_readiness_and_require_a_new_press() {
        let mut app = input_app();
        app.world_mut().write_message(MenuCommand::Confirm);
        app.update();
        app.world_mut()
            .write_message(MenuCommand::SelectMode(LobbyMode::TwoKeyboards));
        app.update();
        assert!(app.world().resource::<LobbyAssignments>().is_ready());
        assert!(matches!(
            *app.world().resource::<NextState<GameState>>(),
            NextState::Unchanged
        ));
        app.world_mut().write_message(MenuCommand::Confirm);
        app.update();
        assert!(matches!(
            *app.world().resource::<NextState<GameState>>(),
            NextState::Pending(GameState::Loading)
        ));
    }

    #[test]
    fn only_the_last_click_counts_before_keyboard_confirmation() {
        let mut app = input_app();
        app.world_mut().write_message(MenuCommand::Credits);
        app.world_mut()
            .write_message(MenuCommand::SelectMode(LobbyMode::TwoKeyboards));
        press_key(&mut app, KeyCode::Space);
        assert!(matches!(
            *app.world().resource::<NextState<GameState>>(),
            NextState::Pending(GameState::Loading)
        ));
    }

    #[test]
    fn credits_take_priority_over_quit_and_mode_selection() {
        let mut app = input_app();
        app.world_mut().write_message(MenuCommand::Credits);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Digit3);
        press_key(&mut app, KeyCode::Escape);
        assert!(app.world().resource::<crate::input::CreditsOpen>().0);
        assert!(!app.world().resource::<LobbyAssignments>().is_ready());
        assert!(app.should_exit().is_none());
    }

    #[test]
    fn disconnect_in_credits_clears_readiness_before_start() {
        use bevy::input::gamepad::{GamepadConnection, GamepadConnectionEvent};
        let mut app = input_app();
        let pad = connect_gamepad(&mut app);
        press_key(&mut app, KeyCode::Digit2);
        set_button(&mut app, pad, GamepadButton::South, 1.0);
        app.update();
        assert!(app.world().resource::<LobbyAssignments>().is_ready());
        set_button(&mut app, pad, GamepadButton::North, 1.0);
        app.update();
        assert!(app.world().resource::<crate::input::CreditsOpen>().0);
        app.world_mut().write_message(GamepadConnectionEvent::new(
            pad,
            GamepadConnection::Disconnected,
        ));
        app.update();
        assert!(!app.world().resource::<LobbyAssignments>().is_ready());
        press_key(&mut app, KeyCode::Escape);
        press_key(&mut app, KeyCode::Space);
        assert!(matches!(
            *app.world().resource::<NextState<GameState>>(),
            NextState::Unchanged
        ));
    }

    #[test]
    fn r_restarts_at_level_one_during_play_pause_and_completion() {
        for state in [GameState::Playing, GameState::Paused, GameState::Complete] {
            let mut app = input_app();
            press_key(&mut app, KeyCode::Digit3);
            app.world_mut()
                .resource_mut::<LevelLifecycleConfig>()
                .select_destination("level-003.tmx");
            app.world_mut()
                .resource_mut::<NextState<GameState>>()
                .set(state);
            app.update();
            press_key(&mut app, KeyCode::KeyN);
            assert!(matches!(
                app.world().resource::<NextState<GameState>>(),
                NextState::Unchanged
            ));
            app.world_mut().resource_mut::<RunTimer>().elapsed = std::time::Duration::from_secs(75);
            press_key(&mut app, KeyCode::KeyR);
            app.update();
            assert!(app.world().resource::<RunTimer>().elapsed.is_zero());
            assert_eq!(
                *app.world().resource::<State<GameState>>().get(),
                GameState::Loading
            );
            assert_eq!(
                app.world().resource::<LevelLifecycleConfig>().asset_path,
                "levels/level-001.tmx"
            );
        }
    }

    #[test]
    fn lobby_shortcut_works_even_with_a_missing_gamepad() {
        let mut app = input_app();
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Paused);
        app.update();
        assert!(!app.world().resource::<LobbyAssignments>().is_ready());
        press_key(&mut app, KeyCode::KeyL);
        app.update();
        assert_eq!(
            *app.world().resource::<State<GameState>>().get(),
            GameState::Lobby
        );
        assert!(!app.world().resource::<Time<Virtual>>().is_paused());
    }

    #[test]
    fn escape_pauses_without_quitting_and_space_resumes() {
        let mut app = input_app();
        press_key(&mut app, KeyCode::Digit3);
        press_key(&mut app, KeyCode::Space);
        app.update();
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Playing);
        app.update();
        app.update();
        assert_eq!(
            *app.world().resource::<State<GameState>>().get(),
            GameState::Playing
        );

        release_key(&mut app, KeyCode::Space);
        press_key(&mut app, KeyCode::Space);
        app.update();
        assert_eq!(
            *app.world().resource::<State<GameState>>().get(),
            GameState::Playing
        );
        release_key(&mut app, KeyCode::Space);

        press_key(&mut app, KeyCode::Escape);
        app.update();
        app.update();
        assert_eq!(
            *app.world().resource::<State<GameState>>().get(),
            GameState::Paused
        );
        assert!(app.should_exit().is_none());

        release_key(&mut app, KeyCode::Escape);
        press_key(&mut app, KeyCode::Space);
        app.update();
        assert_eq!(
            *app.world().resource::<State<GameState>>().get(),
            GameState::Playing
        );
    }

    #[test]
    fn start_pauses_play_and_resumes_only_after_a_fresh_press_with_released_controls() {
        let mut app = input_app();
        let gamepad = connect_gamepad(&mut app);
        {
            let mut lobby = app.world_mut().resource_mut::<LobbyAssignments>();
            lobby.select_mode(LobbyMode::GamepadAndKeyboard);
            lobby.join_gamepad(gamepad);
        }
        app.update();
        for state in [GameState::Loading, GameState::Playing] {
            app.world_mut()
                .resource_mut::<NextState<GameState>>()
                .set(state);
            app.update();
            app.update();
        }

        set_button(&mut app, gamepad, GamepadButton::Start, 1.0);
        app.update();
        app.update();
        assert_eq!(
            *app.world().resource::<State<GameState>>().get(),
            GameState::Paused
        );

        // Start is still held from the pause press, so it cannot resume.
        app.update();
        assert_eq!(
            *app.world().resource::<State<GameState>>().get(),
            GameState::Paused
        );

        set_button(&mut app, gamepad, GamepadButton::Start, 0.0);
        app.update();
        set_button(&mut app, gamepad, GamepadButton::Start, 1.0);
        app.update();
        app.update();
        assert_eq!(
            *app.world().resource::<State<GameState>>().get(),
            GameState::Playing
        );
    }

    #[test]
    fn returning_to_lobby_beats_a_simultaneous_restart_in_both_menus() {
        for state in [GameState::Paused, GameState::Complete] {
            let mut app = input_app();
            app.world_mut()
                .resource_mut::<LobbyAssignments>()
                .select_mode(LobbyMode::TwoKeyboards);
            app.world_mut()
                .resource_mut::<NextState<GameState>>()
                .set(state);
            app.update();
            assert_eq!(*app.world().resource::<RunReadiness>(), RunReadiness::Ready);
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(KeyCode::KeyR);
            app.world_mut().write_message(MenuCommand::ReturnToLobby);
            app.update();
            assert!(matches!(
                app.world().resource::<NextState<GameState>>(),
                NextState::Pending(GameState::Lobby)
            ));
            assert!(!app.world().resource::<RunTimer>().ranked);
        }
    }
}
