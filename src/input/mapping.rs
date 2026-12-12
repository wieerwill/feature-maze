use bevy::prelude::*;

use super::{LobbyAssignments, RawMovementIntent, SemanticAction, SemanticActionBuffer};
use crate::{
    model::{GameTuning, PlayerId},
    state::GameplaySet,
};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum MovementTransform {
    #[default]
    Identity,
    InvertX,
    InvertY,
    Rotate90,
    Rotate180,
    Rotate270,
}

impl MovementTransform {
    pub fn apply(self, input: Vec2) -> Vec2 {
        match self {
            Self::Identity => input,
            Self::InvertX => Vec2::new(-input.x, input.y),
            Self::InvertY => Vec2::new(input.x, -input.y),
            Self::Rotate90 => Vec2::new(-input.y, input.x),
            Self::Rotate180 => -input,
            Self::Rotate270 => Vec2::new(input.y, -input.x),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ActionBindingMapping {
    #[default]
    Standard,
    SwapCastAndInteract,
}

impl ActionBindingMapping {
    pub fn apply(self, action: SemanticAction) -> SemanticAction {
        match (self, action) {
            (Self::SwapCastAndInteract, SemanticAction::Cast) => SemanticAction::Interact,
            (Self::SwapCastAndInteract, SemanticAction::Interact) => SemanticAction::Cast,
            (Self::Standard, action) => action,
        }
    }
}

#[derive(Resource, Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct InputMappings {
    movement: [MovementTransform; 2],
    actions: [ActionBindingMapping; 2],
    revision: u64,
}

impl InputMappings {
    pub fn set_movement(&mut self, player: PlayerId, transform: MovementTransform) {
        let current = &mut self.movement[player_index(player)];
        if *current != transform {
            *current = transform;
            self.revision += 1;
        }
    }

    pub fn set_actions(&mut self, player: PlayerId, mapping: ActionBindingMapping) {
        let current = &mut self.actions[player_index(player)];
        if *current != mapping {
            *current = mapping;
            self.revision += 1;
        }
    }

    pub fn movement(&self, player: PlayerId) -> MovementTransform {
        self.movement[player_index(player)]
    }

    pub fn map_action(&self, player: PlayerId, action: SemanticAction) -> SemanticAction {
        self.actions[player_index(player)].apply(action)
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }
}

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct MappedMovementIntent([Vec2; 2]);

impl MappedMovementIntent {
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

#[derive(Resource, Default)]
pub struct InputGate {
    revision: u64,
    blocked: bool,
}

impl InputGate {
    pub fn is_blocked(&self) -> bool {
        self.blocked
    }

    pub(super) fn block_until_neutral(&mut self) {
        self.blocked = true;
    }
}

fn player_index(player: PlayerId) -> usize {
    match player {
        PlayerId::One => 0,
        PlayerId::Two => 1,
    }
}

pub(super) fn input_plugin(app: &mut App) {
    app.init_resource::<InputMappings>()
        .init_resource::<MappedMovementIntent>()
        .init_resource::<InputGate>()
        .add_systems(
            Update,
            (update_input_gate, apply_movement_mapping)
                .chain()
                .in_set(GameplaySet::InputMapping),
        );
}

fn update_input_gate(
    assignments: Res<LobbyAssignments>,
    mappings: Res<InputMappings>,
    gamepads: Query<&Gamepad>,
    keyboard: Res<ButtonInput<KeyCode>>,
    tuning: Res<GameTuning>,
    mut gate: ResMut<InputGate>,
    mut actions: ResMut<SemanticActionBuffer>,
) {
    advance_gate(
        &mut gate,
        mappings.revision(),
        controls_are_neutral(&assignments, &gamepads, &keyboard, tuning.input_deadzone),
        &mut actions,
    );
}

fn advance_gate(
    gate: &mut InputGate,
    revision: u64,
    controls_neutral: bool,
    actions: &mut SemanticActionBuffer,
) {
    if gate.revision != revision {
        gate.revision = revision;
        gate.blocked = true;
        actions.clear();
    }
    if gate.blocked && controls_neutral {
        gate.blocked = false;
    }
    if gate.blocked {
        actions.clear();
    }
}

pub(super) fn controls_are_neutral(
    assignments: &LobbyAssignments,
    gamepads: &Query<&Gamepad>,
    keyboard: &ButtonInput<KeyCode>,
    deadzone: f32,
) -> bool {
    PlayerId::ALL.into_iter().all(|player| {
        let Some(binding) = assignments.binding(player) else {
            return true;
        };
        match binding {
            super::DeviceBinding::Gamepad(entity) => match gamepads.get(entity) {
                Err(_) => false,
                Ok(gamepad) => gamepad_controls_are_neutral(
                    gamepad.left_stick(),
                    gamepad.dpad(),
                    gamepad.pressed(GamepadButton::South),
                    gamepad.pressed(GamepadButton::East),
                    deadzone,
                ),
            },
            super::DeviceBinding::KeyboardWASD => keyboard_controls_are_neutral(
                keyboard,
                [
                    KeyCode::KeyW,
                    KeyCode::KeyA,
                    KeyCode::KeyS,
                    KeyCode::KeyD,
                    KeyCode::KeyF,
                    KeyCode::KeyG,
                ],
            ),
            super::DeviceBinding::KeyboardArrows => keyboard_controls_are_neutral(
                keyboard,
                [
                    KeyCode::ArrowUp,
                    KeyCode::ArrowDown,
                    KeyCode::ArrowLeft,
                    KeyCode::ArrowRight,
                    KeyCode::KeyK,
                    KeyCode::KeyL,
                ],
            ),
        }
    })
}

fn gamepad_controls_are_neutral(
    stick: Vec2,
    dpad: Vec2,
    cast_pressed: bool,
    interact_pressed: bool,
    deadzone: f32,
) -> bool {
    stick.length() <= deadzone && dpad == Vec2::ZERO && !cast_pressed && !interact_pressed
}

fn keyboard_controls_are_neutral<const N: usize>(
    keyboard: &ButtonInput<KeyCode>,
    controls: [KeyCode; N],
) -> bool {
    !keyboard.any_pressed(controls)
}

fn apply_movement_mapping(
    raw: Res<RawMovementIntent>,
    mappings: Res<InputMappings>,
    gate: Res<InputGate>,
    mut mapped: ResMut<MappedMovementIntent>,
) {
    for player in PlayerId::ALL {
        mapped.0[player_index(player)] = if gate.is_blocked() {
            Vec2::ZERO
        } else {
            mappings.movement(player).apply(raw.get(player))
        };
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::*;

    use super::{
        ActionBindingMapping, InputGate, InputMappings, MovementTransform, advance_gate,
        gamepad_controls_are_neutral, keyboard_controls_are_neutral,
    };
    use crate::{input::SemanticAction, model::PlayerId};

    #[test]
    fn every_cardinal_and_diagonal_vector_has_the_expected_absolute_transform() {
        let vectors = [
            Vec2::X,
            Vec2::NEG_X,
            Vec2::Y,
            Vec2::NEG_Y,
            Vec2::new(1.0, 1.0).normalize(),
            Vec2::new(1.0, -1.0).normalize(),
            Vec2::new(-1.0, 1.0).normalize(),
            Vec2::new(-1.0, -1.0).normalize(),
        ];
        for vector in vectors {
            let cases = [
                (MovementTransform::Identity, vector),
                (MovementTransform::InvertX, Vec2::new(-vector.x, vector.y)),
                (MovementTransform::InvertY, Vec2::new(vector.x, -vector.y)),
                (MovementTransform::Rotate90, Vec2::new(-vector.y, vector.x)),
                (MovementTransform::Rotate180, -vector),
                (MovementTransform::Rotate270, Vec2::new(vector.y, -vector.x)),
            ];
            for (transform, expected) in cases {
                let result = transform.apply(vector);
                assert_eq!(result, expected);
                assert!((result.length() - vector.length()).abs() < 0.001);
            }
        }
        assert_eq!(MovementTransform::Rotate90.apply(Vec2::X), Vec2::Y);
        assert_eq!(MovementTransform::Rotate270.apply(Vec2::X), Vec2::NEG_Y);
    }

    #[test]
    fn setting_the_same_rotation_twice_replaces_instead_of_composing() {
        let mut mappings = InputMappings::default();
        mappings.set_movement(PlayerId::One, MovementTransform::Rotate90);
        let after_first = mappings.movement(PlayerId::One).apply(Vec2::X);
        mappings.set_movement(PlayerId::One, MovementTransform::Rotate90);
        let after_second = mappings.movement(PlayerId::One).apply(Vec2::X);
        assert_eq!(after_first, Vec2::Y);
        assert_eq!(after_second, after_first);
    }

    #[test]
    fn identity_restores_standard_controls_and_players_remain_independent() {
        let mut mappings = InputMappings::default();
        mappings.set_movement(PlayerId::One, MovementTransform::InvertX);
        mappings.set_movement(PlayerId::Two, MovementTransform::Rotate180);
        mappings.set_movement(PlayerId::One, MovementTransform::Identity);
        assert_eq!(mappings.movement(PlayerId::One).apply(Vec2::X), Vec2::X);
        assert_eq!(mappings.movement(PlayerId::Two).apply(Vec2::X), Vec2::NEG_X);
    }

    #[test]
    fn action_binding_permutation_is_independent_and_restorable() {
        let mut mappings = InputMappings::default();
        mappings.set_actions(PlayerId::One, ActionBindingMapping::SwapCastAndInteract);
        assert_eq!(
            mappings.map_action(PlayerId::One, SemanticAction::Cast),
            SemanticAction::Interact
        );
        assert_eq!(
            mappings.map_action(PlayerId::Two, SemanticAction::Cast),
            SemanticAction::Cast
        );
        mappings.set_actions(PlayerId::One, ActionBindingMapping::Standard);
        assert_eq!(
            mappings.map_action(PlayerId::One, SemanticAction::Cast),
            SemanticAction::Cast
        );
    }

    #[test]
    fn mapping_revisions_gate_until_all_controls_are_neutral_and_clear_stale_actions() {
        let mut gate = InputGate::default();
        let mut actions = super::SemanticActionBuffer::default();
        actions.push(super::super::actions::ActionEdge {
            player: PlayerId::One,
            action: SemanticAction::Cast,
        });

        advance_gate(&mut gate, 1, false, &mut actions);
        assert!(gate.is_blocked());
        assert!(actions.take_pending().is_empty());

        advance_gate(&mut gate, 1, false, &mut actions);
        assert!(gate.is_blocked());
        advance_gate(&mut gate, 1, true, &mut actions);
        assert!(!gate.is_blocked());
        advance_gate(&mut gate, 2, false, &mut actions);
        assert!(gate.is_blocked());
        advance_gate(&mut gate, 2, true, &mut actions);
        assert!(!gate.is_blocked());
        actions.push(super::super::actions::ActionEdge {
            player: PlayerId::One,
            action: SemanticAction::Cast,
        });
        advance_gate(&mut gate, 2, false, &mut actions);
        assert_eq!(actions.take_pending().len(), 1);
    }

    #[test]
    fn gate_waits_for_stick_dpad_movement_and_action_controls_to_release() {
        assert!(gamepad_controls_are_neutral(
            Vec2::new(0.19, 0.0),
            Vec2::ZERO,
            false,
            false,
            0.2
        ));
        for (stick, dpad, cast, interact) in [
            (Vec2::X, Vec2::ZERO, false, false),
            (Vec2::ZERO, Vec2::Y, false, false),
            (Vec2::ZERO, Vec2::ZERO, true, false),
            (Vec2::ZERO, Vec2::ZERO, false, true),
        ] {
            assert!(!gamepad_controls_are_neutral(
                stick, dpad, cast, interact, 0.2
            ));
        }

        let mut keys = ButtonInput::default();
        assert!(keyboard_controls_are_neutral(
            &keys,
            [KeyCode::KeyW, KeyCode::KeyF]
        ));
        keys.press(KeyCode::KeyW);
        assert!(!keyboard_controls_are_neutral(
            &keys,
            [KeyCode::KeyW, KeyCode::KeyF]
        ));
        keys.release(KeyCode::KeyW);
        keys.press(KeyCode::KeyF);
        assert!(!keyboard_controls_are_neutral(
            &keys,
            [KeyCode::KeyW, KeyCode::KeyF]
        ));
    }
}
