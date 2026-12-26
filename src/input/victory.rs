use bevy::{input::keyboard::KeyboardInput, prelude::*};

use super::{
    MenuCommand,
    menu::MenuActions,
    run_menu::{RunControls, RunNavigation},
};
use crate::{leaderboard::Victory, state::GameState};

pub(crate) const NAME_KEY_COLUMNS: usize = 10;
pub(crate) const NAME_BACKSPACE: u8 = b'<';
pub(crate) const NAME_KEYS: &[u8; 40] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-' <";

/// Processes rejoin presses before player bindings are rebuilt for the next input sample.
pub(super) fn input_plugin(app: &mut App) {
    app.add_message::<KeyboardInput>().add_systems(
        Update,
        handle_victory_input
            .before(super::devices::rebuild_changed_player_bindings)
            .run_if(in_state(GameState::Complete)),
    );
}

/// Handles exits and replay before score entry. Name focus suppresses keyboard shortcuts
/// so R and L type letters while clicks and gamepad commands remain available.
fn handle_victory_input(
    mut menu: MenuActions,
    mut keys: MessageReader<KeyboardInput>,
    pads: Query<&Gamepad>,
    mut controls: RunControls,
    mut navigation: RunNavigation,
    mut victory: ResMut<Victory>,
) {
    // Discard text produced by movement on the frame the goal was reached.
    if navigation.state.is_changed() {
        keys.clear();
    }
    let joined = controls.refresh();
    let click = menu.take_latest_click();
    let pad = |button| pads.iter().any(|g| g.just_pressed(button));
    let pressed = |command| {
        click == Some(command)
            || (!victory.name_focused && menu.pressed(command))
            || match command {
                MenuCommand::GamepadRestart => menu.pressed(command),
                MenuCommand::Quit => pad(GamepadButton::Select),
                MenuCommand::ReturnToLobby => pad(GamepadButton::East),
                _ => false,
            }
    };
    if navigation.try_exit(pressed) || navigation.try_restart(&controls, pressed) {
        return;
    }
    let can_edit_score = victory.has_pending_score();
    if !can_edit_score {
        return;
    }
    let name_field_clicked = click == Some(MenuCommand::EditName);
    if name_field_clicked {
        victory.name_focused = true;
    }
    let save_with_enter = edit_team_name_with_keyboard(&mut victory, keys.read());
    navigate_name_keys(&mut victory, pad);
    // South can rejoin a controller or type a character, never both.
    let confirm = pad(GamepadButton::South) && !joined;
    if let Some(index) = confirmed_name_key(click, confirm, victory.selected_key) {
        apply_name_key(&mut victory, index);
    }
    let save_requested =
        save_with_enter || click == Some(MenuCommand::SaveScore) || pad(GamepadButton::Start);
    if save_requested {
        victory.save_score();
    }
}

/// Returns a save request when Enter is pressed in the focused field.
/// Backspace may repeat, but held movement keys cannot fill the team name.
fn edit_team_name_with_keyboard<'a>(
    victory: &mut ResMut<Victory>,
    events: impl Iterator<Item = &'a KeyboardInput>,
) -> bool {
    let mut save = false;
    for event in events.filter(|event| event.state.is_pressed()) {
        let fresh_press = !event.repeat;
        let accepts_text = victory.name_focused && fresh_press;
        match event.key_code {
            KeyCode::Escape => victory.name_focused = false,
            KeyCode::Enter | KeyCode::NumpadEnter if fresh_press => {
                if victory.name_focused {
                    save = true;
                } else {
                    victory.name_focused = true;
                }
            }
            KeyCode::Backspace if victory.name_focused => {
                victory.backspace();
            }
            _ if accepts_text => {
                if let Some(text) = &event.text {
                    victory.append_name_chars(text.chars());
                }
            }
            _ => {}
        }
    }
    save
}

/// Wraps the selection within its row or column at each edge of the on-screen keyboard.
fn navigate_name_keys(victory: &mut ResMut<Victory>, pressed: impl Fn(GamepadButton) -> bool) {
    const ROWS: usize = NAME_KEYS.len() / NAME_KEY_COLUMNS;
    for (button, columns, rows) in [
        (GamepadButton::DPadLeft, NAME_KEY_COLUMNS - 1, 0),
        (GamepadButton::DPadRight, 1, 0),
        (GamepadButton::DPadUp, 0, ROWS - 1),
        (GamepadButton::DPadDown, 0, 1),
    ] {
        if pressed(button) {
            let row = (victory.selected_key / NAME_KEY_COLUMNS + rows) % ROWS;
            let column = (victory.selected_key % NAME_KEY_COLUMNS + columns) % NAME_KEY_COLUMNS;
            victory.selected_key = row * NAME_KEY_COLUMNS + column;
        }
    }
}

/// A clicked key takes precedence over a simultaneous gamepad confirmation.
fn confirmed_name_key(click: Option<MenuCommand>, confirm: bool, selected: usize) -> Option<usize> {
    match click {
        Some(MenuCommand::NameKey(index)) => Some(index),
        _ => confirm.then_some(selected),
    }
}

/// Keeps the gamepad cursor on the last key used, including keys chosen with the mouse.
fn apply_name_key(victory: &mut ResMut<Victory>, index: usize) {
    let Some(&key) = NAME_KEYS.get(index) else {
        return;
    };
    victory.selected_key = index;
    if key == NAME_BACKSPACE {
        victory.backspace();
    } else {
        victory.append_name_chars([char::from(key)]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::{
        LobbyAssignments, LobbyMode,
        test_support::{connect_gamepad, input_app, set_button},
    };
    use crate::level_timer::RunTimer;
    use bevy::input::{ButtonState, keyboard::Key};

    /// Enters victory with a pending score before the test sends its first keystroke.
    fn victory_app() -> App {
        let mut app = input_app();
        app.world_mut()
            .resource_mut::<LobbyAssignments>()
            .select_mode(LobbyMode::TwoKeyboards);
        app.insert_resource(Victory::new(
            &RunTimer {
                ranked: true,
                ..default()
            },
            "",
        ));
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Complete);
        app.update();
        app
    }

    #[test]
    fn idle_frames_do_not_invalidate_victory_ui() {
        let mut app = victory_app();
        let changed = app.world().resource_ref::<Victory>().last_changed();
        app.update();
        assert_eq!(
            app.world().resource_ref::<Victory>().last_changed(),
            changed
        );
    }

    #[test]
    fn letters_do_not_restart_or_return_to_lobby_while_typing() {
        let mut app = victory_app();
        for (key_code, text) in [
            (KeyCode::KeyR, "r"),
            (KeyCode::KeyL, "l"),
            (KeyCode::Space, " "),
            (KeyCode::Backspace, ""),
        ] {
            app.world_mut().write_message(KeyboardInput {
                key_code,
                logical_key: Key::Character(text.into()),
                text: Some(text.into()),
                state: ButtonState::Pressed,
                repeat: false,
                window: Entity::PLACEHOLDER,
            });
            app.update();
        }
        assert_eq!(app.world().resource::<Victory>().team_name(), "rl");
        app.world_mut().write_message(MenuCommand::ReturnToLobby);
        app.update();
        app.update();
        assert_eq!(
            *app.world().resource::<State<GameState>>().get(),
            GameState::Lobby
        );
    }

    #[test]
    fn held_gameplay_key_cannot_fill_the_name_field() {
        let mut app = victory_app();
        app.world_mut().write_message(KeyboardInput {
            key_code: KeyCode::KeyW,
            logical_key: Key::Character("w".into()),
            text: Some("w".into()),
            state: ButtonState::Pressed,
            repeat: true,
            window: Entity::PLACEHOLDER,
        });
        app.update();
        assert!(app.world().resource::<Victory>().team_name().is_empty());
    }

    #[test]
    fn gamepad_keyboard_wraps_and_accepts_a_fresh_south_press() {
        let mut app = victory_app();
        let pad = connect_gamepad(&mut app);
        for button in [
            GamepadButton::DPadUp,
            GamepadButton::DPadLeft,
            GamepadButton::DPadRight,
            GamepadButton::South,
        ] {
            set_button(&mut app, pad, button, 1.);
            app.update();
            app.update();
            set_button(&mut app, pad, button, 0.);
            app.update();
        }
        assert_eq!(app.world().resource::<Victory>().team_name(), "4");
        app.world_mut().write_message(MenuCommand::NameKey(39));
        app.update();
        assert!(app.world().resource::<Victory>().team_name().is_empty());
        set_button(&mut app, pad, GamepadButton::West, 1.);
        app.update();
        app.update();
        assert_eq!(
            *app.world().resource::<State<GameState>>().get(),
            GameState::Loading
        );
        assert!(app.world().resource::<RunTimer>().ranked);
    }

    #[test]
    fn clicked_key_takes_priority_over_gamepad_confirmation() {
        let mut app = victory_app();
        let pad = connect_gamepad(&mut app);
        set_button(&mut app, pad, GamepadButton::South, 1.);
        app.world_mut().write_message(MenuCommand::NameKey(2));
        app.update();

        let victory = app.world().resource::<Victory>();
        assert_eq!(victory.team_name(), "C");
        assert_eq!(victory.selected_key, 2);
    }

    #[test]
    fn joining_with_south_does_not_type_a_character() {
        let mut app = victory_app();
        app.world_mut()
            .resource_mut::<LobbyAssignments>()
            .select_mode(LobbyMode::TwoGamepads);
        let pad = connect_gamepad(&mut app);
        set_button(&mut app, pad, GamepadButton::South, 1.);
        app.update();
        assert!(app.world().resource::<Victory>().team_name().is_empty());
    }

    #[test]
    fn lost_device_blocks_replay_but_allows_lobby() {
        let mut app = victory_app();
        app.world_mut()
            .resource_mut::<LobbyAssignments>()
            .select_mode(LobbyMode::TwoGamepads);
        app.world_mut().write_message(MenuCommand::Restart);
        app.update();
        app.update();
        assert_eq!(
            *app.world().resource::<State<GameState>>().get(),
            GameState::Complete
        );
        app.world_mut().write_message(MenuCommand::ReturnToLobby);
        app.update();
        app.update();
        assert_eq!(
            *app.world().resource::<State<GameState>>().get(),
            GameState::Lobby
        );
    }
}
