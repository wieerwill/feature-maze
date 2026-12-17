use bevy::prelude::*;

use super::devices::GamepadJoinPresses;
use super::menu::{MenuActions, MenuCommand};
use crate::{model::PlayerId, state::GameState};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LobbyMode {
    TwoGamepads,
    GamepadAndKeyboard,
    TwoKeyboards,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DeviceBinding {
    Gamepad(Entity),
    KeyboardWASD,
    KeyboardArrows,
}

#[derive(Resource)]
pub struct LobbyAssignments {
    pub mode: Option<LobbyMode>,
    slots: [Option<DeviceBinding>; 2],
}

impl Default for LobbyAssignments {
    fn default() -> Self {
        Self {
            mode: Some(LobbyMode::TwoGamepads),
            slots: [None, None],
        }
    }
}

impl LobbyAssignments {
    pub fn select_mode(&mut self, mode: LobbyMode) {
        if self.mode == Some(mode) {
            return;
        }
        self.mode = Some(mode);
        self.slots = match mode {
            LobbyMode::TwoGamepads => [None, None],
            LobbyMode::GamepadAndKeyboard => [None, Some(DeviceBinding::KeyboardArrows)],
            LobbyMode::TwoKeyboards => [
                Some(DeviceBinding::KeyboardWASD),
                Some(DeviceBinding::KeyboardArrows),
            ],
        };
    }

    pub fn join_gamepad(&mut self, gamepad: Entity) -> bool {
        if self.slots.contains(&Some(DeviceBinding::Gamepad(gamepad))) {
            return false;
        }
        let binding = DeviceBinding::Gamepad(gamepad);
        match self.mode {
            Some(LobbyMode::TwoGamepads) => {
                let Some(slot) = self.slots.iter_mut().find(|slot| slot.is_none()) else {
                    return false;
                };
                *slot = Some(binding);
                true
            }
            Some(LobbyMode::GamepadAndKeyboard) if self.slots[0].is_none() => {
                self.slots[0] = Some(binding);
                true
            }
            _ => false,
        }
    }

    pub fn unbind_gamepad(&mut self, gamepad: Entity) -> Option<PlayerId> {
        let player = PlayerId::ALL
            .into_iter()
            .find(|player| self.binding(*player) == Some(DeviceBinding::Gamepad(gamepad)))?;
        self.slots[player_index(player)] = None;
        Some(player)
    }

    pub fn rejoin_gamepad(&mut self, player: PlayerId, gamepad: Entity) -> bool {
        let player_slot = player_index(player);
        let can_use_gamepad = matches!(self.mode, Some(LobbyMode::TwoGamepads))
            || (self.mode == Some(LobbyMode::GamepadAndKeyboard) && player == PlayerId::One);
        if !can_use_gamepad
            || self.slots[player_slot].is_some()
            || self.slots.contains(&Some(DeviceBinding::Gamepad(gamepad)))
        {
            return false;
        }
        self.slots[player_slot] = Some(DeviceBinding::Gamepad(gamepad));
        true
    }

    pub fn binding(&self, player: PlayerId) -> Option<DeviceBinding> {
        self.slots[player_index(player)]
    }

    pub fn is_ready(&self) -> bool {
        self.slots.iter().all(Option::is_some)
    }
}

fn player_index(player: PlayerId) -> usize {
    match player {
        PlayerId::One => 0,
        PlayerId::Two => 1,
    }
}

#[derive(Resource, Default)]
pub(crate) struct CreditsOpen(pub bool);

pub(super) fn unbind_disconnected(
    mut connections: MessageReader<bevy::input::gamepad::GamepadConnectionEvent>,
    mut assignments: ResMut<LobbyAssignments>,
) {
    for event in connections.read().filter(|event| event.disconnected()) {
        assignments.unbind_gamepad(event.gamepad);
    }
}

pub(super) fn read_lobby_input(
    menu: MenuActions,
    join_presses: GamepadJoinPresses,
    mut assignments: ResMut<LobbyAssignments>,
    mut next_state: ResMut<NextState<GameState>>,
    mut credits: ResMut<CreditsOpen>,
    mut exits: MessageWriter<AppExit>,
    mut clicks: MessageReader<MenuCommand>,
) {
    let click = clicks.read().last().copied();
    let pressed = |command| click == Some(command) || menu.pressed(command);
    if credits.0 {
        if pressed(MenuCommand::Back) {
            credits.0 = false;
        }
        return;
    }
    if pressed(MenuCommand::Credits) {
        credits.0 = true;
        return;
    }
    if !cfg!(target_arch = "wasm32") && pressed(MenuCommand::Quit) {
        exits.write(AppExit::Success);
        return;
    }
    // Earlier modes win when multiple shortcuts fire together.
    for mode in [
        LobbyMode::TwoGamepads,
        LobbyMode::GamepadAndKeyboard,
        LobbyMode::TwoKeyboards,
    ] {
        if pressed(MenuCommand::SelectMode(mode)) {
            assignments.select_mode(mode);
            break;
        }
    }

    for gamepad in join_presses.fresh() {
        assignments.join_gamepad(gamepad);
    }

    request_start(pressed(MenuCommand::Confirm), &assignments, &mut next_state);
}

fn request_start(
    confirm_pressed: bool,
    assignments: &LobbyAssignments,
    next_state: &mut NextState<GameState>,
) {
    if confirm_pressed && assignments.is_ready() {
        GameState::Lobby.request_transition(GameState::Loading, next_state);
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::*;

    use super::{DeviceBinding, LobbyAssignments, LobbyMode, request_start};
    use crate::{model::PlayerId, state::GameState};

    #[test]
    fn only_supported_modes_can_become_ready() {
        let mut lobby = LobbyAssignments::default();
        assert_eq!(lobby.mode, Some(LobbyMode::TwoGamepads));
        assert!(!lobby.is_ready());

        let mut world = World::new();
        let first = world.spawn_empty().id();
        let second = world.spawn_empty().id();
        assert!(lobby.join_gamepad(first));
        assert!(!lobby.is_ready());
        assert!(lobby.join_gamepad(second));
        assert!(lobby.is_ready());

        lobby.select_mode(LobbyMode::GamepadAndKeyboard);
        assert_eq!(
            lobby.binding(PlayerId::Two),
            Some(DeviceBinding::KeyboardArrows)
        );
        assert!(!lobby.is_ready());
        assert!(lobby.join_gamepad(first));
        assert!(lobby.is_ready());

        lobby.select_mode(LobbyMode::TwoKeyboards);
        assert!(lobby.is_ready());
        assert_eq!(
            lobby.binding(PlayerId::One),
            Some(DeviceBinding::KeyboardWASD)
        );
        assert_eq!(
            lobby.binding(PlayerId::Two),
            Some(DeviceBinding::KeyboardArrows)
        );
    }

    #[test]
    fn gamepad_join_order_assigns_witch_then_druid_and_rejects_duplicates() {
        let mut lobby = LobbyAssignments::default();
        lobby.select_mode(LobbyMode::TwoGamepads);
        let mut world = World::new();
        let connected_first = world.spawn_empty().id();
        let joined_first = world.spawn_empty().id();
        lobby.join_gamepad(joined_first);
        assert!(!lobby.join_gamepad(joined_first));
        lobby.join_gamepad(connected_first);

        assert_eq!(
            lobby.binding(PlayerId::One),
            Some(DeviceBinding::Gamepad(joined_first))
        );
        assert_eq!(
            lobby.binding(PlayerId::Two),
            Some(DeviceBinding::Gamepad(connected_first))
        );
        assert!(!lobby.join_gamepad(world.spawn_empty().id()));
    }

    #[test]
    fn gamepad_rejoins_only_an_explicitly_vacant_compatible_slot() {
        let mut lobby = LobbyAssignments::default();
        let mut world = World::new();
        lobby.select_mode(LobbyMode::TwoGamepads);
        let witch_gamepad = world.spawn_empty().id();
        let druid_gamepad = world.spawn_empty().id();
        let replacement = world.spawn_empty().id();
        assert!(lobby.join_gamepad(witch_gamepad));
        assert!(lobby.join_gamepad(druid_gamepad));
        assert_eq!(lobby.unbind_gamepad(witch_gamepad), Some(PlayerId::One));
        assert!(!lobby.is_ready());
        assert!(lobby.rejoin_gamepad(PlayerId::One, replacement));
        assert_eq!(
            lobby.binding(PlayerId::One),
            Some(DeviceBinding::Gamepad(replacement))
        );
        assert_eq!(
            lobby.binding(PlayerId::Two),
            Some(DeviceBinding::Gamepad(druid_gamepad))
        );
        assert!(!lobby.rejoin_gamepad(PlayerId::Two, replacement));
    }

    #[test]
    fn reselecting_the_active_mode_keeps_joined_devices() {
        let mut lobby = LobbyAssignments::default();
        let mut world = World::new();
        let gamepad = world.spawn_empty().id();
        lobby.select_mode(LobbyMode::GamepadAndKeyboard);
        assert!(lobby.join_gamepad(gamepad));

        lobby.select_mode(LobbyMode::GamepadAndKeyboard);
        assert_eq!(
            lobby.binding(PlayerId::One),
            Some(DeviceBinding::Gamepad(gamepad))
        );

        lobby.select_mode(LobbyMode::TwoKeyboards);
        lobby.select_mode(LobbyMode::GamepadAndKeyboard);
        assert_eq!(lobby.binding(PlayerId::One), None);
    }

    #[test]
    fn confirm_starts_only_after_both_slots_are_ready() {
        let mut lobby = LobbyAssignments::default();
        lobby.select_mode(LobbyMode::TwoGamepads);
        let mut next_state = NextState::Unchanged;
        request_start(true, &lobby, &mut next_state);
        assert!(matches!(next_state, NextState::Unchanged));

        let mut world = World::new();
        lobby.join_gamepad(world.spawn_empty().id());
        lobby.join_gamepad(world.spawn_empty().id());
        request_start(true, &lobby, &mut next_state);
        assert!(matches!(next_state, NextState::Pending(GameState::Loading)));
    }
}
