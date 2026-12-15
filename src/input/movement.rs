use bevy::prelude::*;

use super::devices::PlayerActions;
use crate::{
    model::PlayerId,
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

pub(super) fn sample_raw_movement(actions: PlayerActions, mut raw: ResMut<RawMovementIntent>) {
    for player in PlayerId::ALL {
        raw.0[player_index(player)] = actions.movement(player);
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

    use super::RawMovementIntent;
    use crate::model::PlayerId;

    #[test]
    fn raw_intents_are_stored_per_player() {
        let mut raw = RawMovementIntent::default();
        raw.set_for_test(PlayerId::One, Vec2::X);
        assert_eq!(raw.get(PlayerId::One), Vec2::X);
        assert_eq!(raw.get(PlayerId::Two), Vec2::ZERO);
        raw.clear();
        assert_eq!(raw.get(PlayerId::One), Vec2::ZERO);
    }
}
