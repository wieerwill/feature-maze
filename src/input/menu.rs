use bevy::{ecs::system::SystemParam, prelude::*};
use bevy_enhanced_input::prelude::*;

/// Commands that are not tied to a character: lobby mode, start/resume, pause, quit.
#[derive(Component, Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum MenuCommand {
    SelectTwoGamepads,
    SelectGamepadAndKeyboard,
    SelectTwoKeyboards,
    Confirm,
    Pause,
    Quit,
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
pub(super) struct PauseGame;

#[derive(InputAction)]
#[action_output(bool)]
pub(super) struct QuitGame;

pub(super) fn input_plugin(app: &mut App) {
    app.add_input_context::<MenuControls>()
        .add_systems(Startup, spawn_menu_controls);
}

fn spawn_menu_controls(mut commands: Commands) {
    let context = commands
        .spawn((Name::new("Menu controls"), MenuControls, GamepadDevice::Any))
        .id();
    spawn_command::<SelectTwoGamepads>(
        &mut commands,
        context,
        MenuCommand::SelectTwoGamepads,
        [
            Binding::from(KeyCode::Digit1),
            GamepadButton::DPadLeft.into(),
        ],
    );
    spawn_command::<SelectGamepadAndKeyboard>(
        &mut commands,
        context,
        MenuCommand::SelectGamepadAndKeyboard,
        [Binding::from(KeyCode::Digit2), GamepadButton::DPadUp.into()],
    );
    spawn_command::<SelectTwoKeyboards>(
        &mut commands,
        context,
        MenuCommand::SelectTwoKeyboards,
        [
            Binding::from(KeyCode::Digit3),
            GamepadButton::DPadRight.into(),
        ],
    );
    spawn_command::<Confirm>(
        &mut commands,
        context,
        MenuCommand::Confirm,
        [Binding::from(KeyCode::Space), GamepadButton::Start.into()],
    );
    spawn_command::<PauseGame>(
        &mut commands,
        context,
        MenuCommand::Pause,
        [Binding::from(KeyCode::Escape), GamepadButton::Start.into()],
    );
    spawn_command::<QuitGame>(
        &mut commands,
        context,
        MenuCommand::Quit,
        [Binding::from(KeyCode::Escape), GamepadButton::Select.into()],
    );
}

fn spawn_command<A: InputAction>(
    commands: &mut Commands,
    context: Entity,
    command: MenuCommand,
    bindings: [Binding; 2],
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
}

impl MenuActions<'_, '_> {
    pub(super) fn pressed(&self, command: MenuCommand) -> bool {
        self.commands.iter().any(|(candidate, events)| {
            *candidate == command && events.contains(ActionEvents::START)
        })
    }
}

#[cfg(test)]
pub(super) fn press_menu_for_test(world: &mut World, command: MenuCommand) {
    world.spawn((command, ActionEvents::START));
}

#[cfg(test)]
mod tests {
    use bevy::prelude::*;

    use super::{MenuActions, MenuCommand};
    use crate::{
        input::{
            DeviceBinding, LobbyAssignments, LobbyMode,
            test_support::{connect_gamepad, input_app, set_button},
        },
        model::PlayerId,
        state::GameState,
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
    fn keyboard_keys_trigger_each_menu_command_once_per_press() {
        let cases = [
            (KeyCode::Digit1, vec![MenuCommand::SelectTwoGamepads]),
            (KeyCode::Digit2, vec![MenuCommand::SelectGamepadAndKeyboard]),
            (KeyCode::Digit3, vec![MenuCommand::SelectTwoKeyboards]),
            (KeyCode::Space, vec![MenuCommand::Confirm]),
            (KeyCode::Escape, vec![MenuCommand::Pause, MenuCommand::Quit]),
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
                vec![MenuCommand::SelectTwoGamepads],
            ),
            (
                GamepadButton::DPadUp,
                vec![MenuCommand::SelectGamepadAndKeyboard],
            ),
            (
                GamepadButton::DPadRight,
                vec![MenuCommand::SelectTwoKeyboards],
            ),
            (
                GamepadButton::Start,
                vec![MenuCommand::Confirm, MenuCommand::Pause],
            ),
            (GamepadButton::Select, vec![MenuCommand::Quit]),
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
}
