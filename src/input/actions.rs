use std::mem;

use bevy::prelude::*;

use super::{DeviceBinding, LobbyAssignments};
use crate::{
    model::PlayerId,
    state::{GameState, GameplaySet},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SemanticAction {
    Cast,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ActionEdge {
    pub player: PlayerId,
    pub action: SemanticAction,
}

#[derive(Resource, Default)]
pub struct SemanticActionBuffer(Vec<ActionEdge>);

impl SemanticActionBuffer {
    pub(super) fn push(&mut self, edge: ActionEdge) {
        if !self.0.contains(&edge) {
            self.0.push(edge);
        }
    }

    pub fn take_pending(&mut self) -> Vec<ActionEdge> {
        mem::take(&mut self.0)
    }

    pub fn take_action(&mut self, action: SemanticAction) -> Vec<ActionEdge> {
        let mut selected = Vec::new();
        self.0.retain(|edge| {
            if edge.action == action {
                selected.push(*edge);
                false
            } else {
                true
            }
        });
        selected
    }

    #[cfg(test)]
    pub(crate) fn push_for_test(&mut self, edge: ActionEdge) {
        self.push(edge);
    }

    pub(crate) fn clear(&mut self) {
        self.0.clear();
    }
}

pub(super) fn input_plugin(app: &mut App) {
    app.init_resource::<SemanticActionBuffer>()
        .add_systems(
            Update,
            sample_semantic_actions
                .in_set(GameplaySet::DeviceSampling)
                .run_if(in_state(GameState::Playing)),
        )
        .add_systems(OnExit(GameState::Playing), clear_pending_actions);
}

fn sample_semantic_actions(
    assignments: Res<LobbyAssignments>,
    gamepads: Query<&Gamepad>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut pending: ResMut<SemanticActionBuffer>,
) {
    for player in PlayerId::ALL {
        let Some(binding) = assignments.binding(player) else {
            continue;
        };
        match binding {
            DeviceBinding::Gamepad(entity) => {
                if let Ok(gamepad) = gamepads.get(entity) {
                    gamepad_action_edges(player, gamepad, &mut pending);
                }
            }
            DeviceBinding::KeyboardWASD => {
                keyboard_action_edges(player, &keyboard, KeyCode::KeyF, &mut pending)
            }
            DeviceBinding::KeyboardArrows => {
                keyboard_action_edges(player, &keyboard, KeyCode::KeyK, &mut pending)
            }
        }
    }
}

fn gamepad_action_edges(player: PlayerId, gamepad: &Gamepad, pending: &mut SemanticActionBuffer) {
    if gamepad.just_pressed(GamepadButton::South) {
        pending.push(ActionEdge {
            player,
            action: SemanticAction::Cast,
        });
    }
}

fn keyboard_action_edges(
    player: PlayerId,
    keyboard: &ButtonInput<KeyCode>,
    cast: KeyCode,
    pending: &mut SemanticActionBuffer,
) {
    if keyboard.just_pressed(cast) {
        pending.push(ActionEdge {
            player,
            action: SemanticAction::Cast,
        });
    }
}

fn clear_pending_actions(mut pending: ResMut<SemanticActionBuffer>) {
    pending.clear();
}

#[cfg(test)]
mod tests {
    use bevy::prelude::*;

    use super::{ActionEdge, SemanticAction, SemanticActionBuffer, keyboard_action_edges};
    use crate::model::PlayerId;

    #[test]
    fn press_hold_release_and_repress_produce_fresh_edges_only() {
        let mut keys = ButtonInput::default();
        let mut buffer = SemanticActionBuffer::default();
        keys.press(KeyCode::KeyF);
        keyboard_action_edges(PlayerId::One, &keys, KeyCode::KeyF, &mut buffer);
        assert_eq!(
            buffer.take_pending(),
            vec![ActionEdge {
                player: PlayerId::One,
                action: SemanticAction::Cast,
            }]
        );

        keys.clear_just_pressed(KeyCode::KeyF);
        keyboard_action_edges(PlayerId::One, &keys, KeyCode::KeyF, &mut buffer);
        assert!(buffer.take_pending().is_empty());

        keys.release(KeyCode::KeyF);
        keys.press(KeyCode::KeyF);
        keyboard_action_edges(PlayerId::One, &keys, KeyCode::KeyF, &mut buffer);
        assert_eq!(buffer.take_pending().len(), 1);
    }

    #[test]
    fn former_interact_keys_produce_no_action() {
        let mut keys = ButtonInput::default();
        let mut buffer = SemanticActionBuffer::default();
        keys.press(KeyCode::KeyG);
        keys.press(KeyCode::KeyL);
        keyboard_action_edges(PlayerId::One, &keys, KeyCode::KeyF, &mut buffer);
        keyboard_action_edges(PlayerId::Two, &keys, KeyCode::KeyK, &mut buffer);
        assert!(buffer.take_pending().is_empty());
    }

    #[test]
    fn action_edges_are_routed_only_to_the_bound_player() {
        let mut keys = ButtonInput::default();
        let mut buffer = SemanticActionBuffer::default();
        keys.press(KeyCode::KeyK);
        keyboard_action_edges(PlayerId::Two, &keys, KeyCode::KeyK, &mut buffer);
        assert_eq!(
            buffer.take_pending(),
            vec![ActionEdge {
                player: PlayerId::Two,
                action: SemanticAction::Cast,
            }]
        );
    }
}
