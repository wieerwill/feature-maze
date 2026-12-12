use bevy::prelude::*;

use super::{DeviceBinding, LobbyAssignments};
use crate::{
    model::{GameTuning, PlayerId},
    state::{GameState, GameplaySet},
};

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct RawMovementIntent([Vec2; 2]);

impl RawMovementIntent {
    pub fn get(&self, player: PlayerId) -> Vec2 {
        self.0[player_index(player)]
    }

    pub(super) fn clear(&mut self) {
        self.0 = [Vec2::ZERO; 2];
    }

    #[cfg(test)]
    pub(crate) fn set_for_test(&mut self, player: PlayerId, intent: Vec2) {
        self.0[player_index(player)] = intent;
    }
}

fn player_index(player: PlayerId) -> usize {
    match player {
        PlayerId::One => 0,
        PlayerId::Two => 1,
    }
}

pub(super) fn sample_raw_movement(
    assignments: Res<LobbyAssignments>,
    gamepads: Query<&Gamepad>,
    keyboard: Res<ButtonInput<KeyCode>>,
    tuning: Res<GameTuning>,
    mut raw: ResMut<RawMovementIntent>,
) {
    for player in PlayerId::ALL {
        raw.0[player_index(player)] = assignments
            .binding(player)
            .map(|binding| {
                movement_for_binding(binding, &gamepads, &keyboard, tuning.input_deadzone)
            })
            .unwrap_or(Vec2::ZERO);
    }
}

fn movement_for_binding(
    binding: DeviceBinding,
    gamepads: &Query<&Gamepad>,
    keyboard: &ButtonInput<KeyCode>,
    deadzone: f32,
) -> Vec2 {
    match binding {
        DeviceBinding::Gamepad(entity) => gamepads
            .get(entity)
            .map(|gamepad| gamepad_movement(gamepad.left_stick(), gamepad.dpad(), deadzone))
            .unwrap_or(Vec2::ZERO),
        DeviceBinding::KeyboardWASD => keyboard_movement(
            keyboard,
            KeyCode::KeyD,
            KeyCode::KeyA,
            KeyCode::KeyW,
            KeyCode::KeyS,
        ),
        DeviceBinding::KeyboardArrows => keyboard_movement(
            keyboard,
            KeyCode::ArrowRight,
            KeyCode::ArrowLeft,
            KeyCode::ArrowUp,
            KeyCode::ArrowDown,
        ),
    }
}

fn gamepad_movement(stick: Vec2, dpad: Vec2, deadzone: f32) -> Vec2 {
    let stick = normalized_input(stick, deadzone);
    if stick != Vec2::ZERO {
        stick
    } else {
        normalized_input(dpad, 0.0)
    }
}

fn keyboard_movement(
    keys: &ButtonInput<KeyCode>,
    right: KeyCode,
    left: KeyCode,
    up: KeyCode,
    down: KeyCode,
) -> Vec2 {
    let input = Vec2::new(axis(keys, right, left), axis(keys, up, down));
    normalized_input(input, 0.0)
}

fn axis(keys: &ButtonInput<KeyCode>, positive: KeyCode, negative: KeyCode) -> f32 {
    f32::from(keys.pressed(positive)) - f32::from(keys.pressed(negative))
}

fn normalized_input(input: Vec2, deadzone: f32) -> Vec2 {
    let magnitude = input.length();
    if magnitude <= deadzone {
        Vec2::ZERO
    } else if magnitude > 1.0 {
        input / magnitude
    } else {
        input
    }
}

pub(super) fn input_plugin(app: &mut App) {
    app.init_resource::<RawMovementIntent>().add_systems(
        Update,
        sample_raw_movement
            .in_set(GameplaySet::DeviceSampling)
            .run_if(in_state(GameState::Playing)),
    );
}

#[cfg(test)]
mod tests {
    use bevy::prelude::*;

    use super::{RawMovementIntent, gamepad_movement, keyboard_movement};
    use crate::model::PlayerId;

    #[test]
    fn gamepad_deadzone_and_stick_precedence_prevent_doubled_input() {
        let cases = [
            (Vec2::new(0.19, 0.0), Vec2::Y, Vec2::Y),
            (Vec2::new(0.4, 0.0), Vec2::Y, Vec2::new(0.4, 0.0)),
            (Vec2::ZERO, Vec2::ZERO, Vec2::ZERO),
        ];
        for (stick, dpad, expected) in cases {
            assert_eq!(gamepad_movement(stick, dpad, 0.2), expected);
        }
    }

    #[test]
    fn analog_magnitude_is_preserved_and_diagonal_maximum_is_normalized() {
        assert_eq!(
            gamepad_movement(Vec2::new(0.6, 0.0), Vec2::ZERO, 0.2),
            Vec2::new(0.6, 0.0)
        );
        let cases = [
            (Vec2::ZERO, Vec2::X, 0.2),
            (Vec2::ZERO, Vec2::new(1.0, 1.0), 0.2),
            (Vec2::new(1.0, 1.0), Vec2::ZERO, 0.2),
        ];
        for (stick, dpad, deadzone) in cases {
            let movement = gamepad_movement(stick, dpad, deadzone);
            assert!((movement.length() - 1.0).abs() < 0.001);
        }
        let diagonal = gamepad_movement(Vec2::ZERO, Vec2::ONE, 0.2);
        assert_eq!(diagonal.x, diagonal.y);
    }

    #[test]
    fn keyboard_sources_are_independent_and_diagonal_speed_is_normalized() {
        let mut keys = ButtonInput::default();
        keys.press(KeyCode::KeyW);
        keys.press(KeyCode::KeyD);
        let witch = keyboard_movement(
            &keys,
            KeyCode::KeyD,
            KeyCode::KeyA,
            KeyCode::KeyW,
            KeyCode::KeyS,
        );
        let druid = keyboard_movement(
            &keys,
            KeyCode::ArrowRight,
            KeyCode::ArrowLeft,
            KeyCode::ArrowUp,
            KeyCode::ArrowDown,
        );
        assert!((witch.length() - 1.0).abs() < 0.001);
        assert_eq!(druid, Vec2::ZERO);

        let mut raw = RawMovementIntent::default();
        raw.0[0] = witch;
        raw.0[1] = druid;
        assert_eq!(raw.get(PlayerId::One), witch);
        assert_eq!(raw.get(PlayerId::Two), Vec2::ZERO);
    }
}
