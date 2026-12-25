use std::mem;

use bevy::prelude::*;

use super::devices::PlayerActions;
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

fn sample_semantic_actions(actions: PlayerActions, mut pending: ResMut<SemanticActionBuffer>) {
    for player in PlayerId::ALL {
        if actions.cast_started(player) {
            pending.push(ActionEdge {
                player,
                action: SemanticAction::Cast,
            });
        }
    }
}

fn clear_pending_actions(mut pending: ResMut<SemanticActionBuffer>) {
    pending.clear();
}

#[cfg(test)]
mod tests {
    use super::{ActionEdge, SemanticAction, SemanticActionBuffer};
    use crate::model::PlayerId;

    #[test]
    fn duplicate_edges_collapse_and_pending_edges_are_taken_once() {
        let mut buffer = SemanticActionBuffer::default();
        let edge = ActionEdge {
            player: PlayerId::One,
            action: SemanticAction::Cast,
        };
        buffer.push(edge);
        buffer.push(edge);
        assert_eq!(buffer.take_pending(), vec![edge]);
        assert!(buffer.take_pending().is_empty());
    }

    #[test]
    fn edges_are_kept_per_player() {
        let mut buffer = SemanticActionBuffer::default();
        buffer.push(ActionEdge {
            player: PlayerId::Two,
            action: SemanticAction::Cast,
        });
        let taken = buffer.take_action(SemanticAction::Cast);
        assert_eq!(taken.len(), 1);
        assert_eq!(taken[0].player, PlayerId::Two);
    }
}
