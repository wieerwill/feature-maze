use bevy::{ecs::system::SystemParam, prelude::*};

use super::{
    LobbyAssignments, MenuCommand,
    devices::{GamepadJoinPresses, PlayerActions},
    menu::MenuActions,
};
use crate::{
    level_timer::RunTimer,
    state::{GameState, GameplayUpdate, no_pause_pending},
    world::lifecycle::LevelLifecycleConfig,
};

pub(super) fn input_plugin(app: &mut App) {
    app.init_resource::<RunReadiness>().add_systems(
        Update,
        restart_with_keyboard
            .after(GameplayUpdate)
            .run_if(no_pause_pending)
            .run_if(in_state(GameState::Playing)),
    );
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
        let mut joined = false;
        for gamepad in self.join_presses.fresh() {
            joined |= self.assignments.join_gamepad(gamepad);
        }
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
mod tests {
    use super::*;
    use crate::input::{LobbyMode, test_support::input_app};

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
