use std::mem;

use bevy::prelude::*;

use super::{DeviceBinding, InputMappings, LobbyAssignments};
use crate::{
    model::PlayerId,
    state::{GameState, GameplaySet},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SemanticAction {
    Cast,
    Interact,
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
    mappings: Res<InputMappings>,
    gamepads: Query<&Gamepad>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut pending: ResMut<SemanticActionBuffer>,
) {
    let mut raw = SemanticActionBuffer::default();
    for player in PlayerId::ALL {
        let Some(binding) = assignments.binding(player) else {
            continue;
        };
        match binding {
            DeviceBinding::Gamepad(entity) => {
                if let Ok(gamepad) = gamepads.get(entity) {
                    gamepad_action_edges(player, gamepad, &mut raw);
                }
            }
            DeviceBinding::KeyboardWASD => {
                keyboard_action_edges(player, &keyboard, KeyCode::KeyF, KeyCode::KeyG, &mut raw)
            }
            DeviceBinding::KeyboardArrows => {
                keyboard_action_edges(player, &keyboard, KeyCode::KeyK, KeyCode::KeyL, &mut raw)
            }
        }
    }
    for edge in raw.take_pending() {
        pending.push(ActionEdge {
            player: edge.player,
            action: mappings.map_action(edge.player, edge.action),
        });
    }
}

fn gamepad_action_edges(player: PlayerId, gamepad: &Gamepad, pending: &mut SemanticActionBuffer) {
    if gamepad.just_pressed(GamepadButton::South) {
        pending.push(ActionEdge {
            player,
            action: SemanticAction::Cast,
        });
    }
    if gamepad.just_pressed(GamepadButton::East) {
        pending.push(ActionEdge {
            player,
            action: SemanticAction::Interact,
        });
    }
}

fn keyboard_action_edges(
    player: PlayerId,
    keyboard: &ButtonInput<KeyCode>,
    cast: KeyCode,
    interact: KeyCode,
    pending: &mut SemanticActionBuffer,
) {
    if keyboard.just_pressed(cast) {
        pending.push(ActionEdge {
            player,
            action: SemanticAction::Cast,
        });
    }
    if keyboard.just_pressed(interact) {
        pending.push(ActionEdge {
            player,
            action: SemanticAction::Interact,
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
        keyboard_action_edges(
            PlayerId::One,
            &keys,
            KeyCode::KeyF,
            KeyCode::KeyG,
            &mut buffer,
        );
        assert_eq!(
            buffer.take_pending(),
            vec![ActionEdge {
                player: PlayerId::One,
                action: SemanticAction::Cast,
            }]
        );

        keys.clear_just_pressed(KeyCode::KeyF);
        keyboard_action_edges(
            PlayerId::One,
            &keys,
            KeyCode::KeyF,
            KeyCode::KeyG,
            &mut buffer,
        );
        assert!(buffer.take_pending().is_empty());

        keys.release(KeyCode::KeyF);
        keys.press(KeyCode::KeyF);
        keyboard_action_edges(
            PlayerId::One,
            &keys,
            KeyCode::KeyF,
            KeyCode::KeyG,
            &mut buffer,
        );
        assert_eq!(buffer.take_pending().len(), 1);
    }

    #[test]
    fn cast_and_interact_are_independent_and_edges_survive_until_consumed_once() {
        let mut keys = ButtonInput::default();
        let mut buffer = SemanticActionBuffer::default();
        keys.press(KeyCode::KeyK);
        keys.press(KeyCode::KeyL);
        keyboard_action_edges(
            PlayerId::Two,
            &keys,
            KeyCode::KeyK,
            KeyCode::KeyL,
            &mut buffer,
        );

        let first_tick = buffer.take_pending();
        assert_eq!(first_tick.len(), 2);
        assert!(first_tick.contains(&ActionEdge {
            player: PlayerId::Two,
            action: SemanticAction::Cast,
        }));
        assert!(first_tick.contains(&ActionEdge {
            player: PlayerId::Two,
            action: SemanticAction::Interact,
        }));
        assert!(buffer.take_pending().is_empty());
    }

    #[test]
    fn consuming_cast_edges_preserves_interaction_edges() {
        let mut buffer = SemanticActionBuffer::default();
        let cast = ActionEdge {
            player: PlayerId::One,
            action: SemanticAction::Cast,
        };
        let interact = ActionEdge {
            player: PlayerId::One,
            action: SemanticAction::Interact,
        };
        buffer.push(cast);
        buffer.push(interact);

        assert_eq!(buffer.take_action(SemanticAction::Cast), vec![cast]);
        assert_eq!(buffer.take_pending(), vec![interact]);
    }

    #[test]
    fn action_edges_are_routed_only_to_the_bound_player() {
        let mut keys = ButtonInput::default();
        let mut buffer = SemanticActionBuffer::default();
        keys.press(KeyCode::KeyK);
        keyboard_action_edges(
            PlayerId::Two,
            &keys,
            KeyCode::KeyK,
            KeyCode::KeyL,
            &mut buffer,
        );
        assert_eq!(
            buffer.take_pending(),
            vec![ActionEdge {
                player: PlayerId::Two,
                action: SemanticAction::Cast,
            }]
        );
    }
}
