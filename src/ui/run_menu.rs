use bevy::prelude::*;

use super::widgets::{ButtonStyle, backdrop};
use crate::{
    input::{MenuCommand, RunReadiness},
    state::GameState,
};

pub(super) fn overlay(name: &'static str, state: GameState) -> impl Bundle {
    (
        Name::new(name),
        DespawnOnExit(state),
        backdrop(),
        ZIndex(200),
    )
}

pub(super) fn spawn_actions<B: Bundle>(
    parent: &mut ChildSpawnerCommands,
    button: impl Fn(MenuCommand, &'static str, &'static str) -> B,
    restart_label: &'static str,
) {
    parent.spawn(button(MenuCommand::Restart, restart_label, "R  /  X"));
    parent.spawn(button(
        MenuCommand::ReturnToLobby,
        "RETURN TO LOBBY",
        "L  /  B",
    ));
    #[cfg(not(target_arch = "wasm32"))]
    parent.spawn(button(MenuCommand::Quit, "QUIT", "Esc  /  Select"));
}

pub(super) fn readiness_hint(
    readiness: &RunReadiness,
    release: &'static str,
    ready: &'static str,
) -> &'static str {
    match readiness {
        RunReadiness::WaitingForGamepad => "Gamepad lost. Press A to rejoin.",
        RunReadiness::ReleaseControls => release,
        RunReadiness::Ready => ready,
    }
}

pub(super) fn action_style(command: MenuCommand, readiness: &RunReadiness) -> ButtonStyle {
    match command {
        MenuCommand::Confirm | MenuCommand::Restart if *readiness != RunReadiness::Ready => {
            ButtonStyle::Disabled
        }
        MenuCommand::Confirm => ButtonStyle::Active,
        _ => ButtonStyle::Normal,
    }
}
