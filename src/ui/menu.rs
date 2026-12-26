use bevy::prelude::*;

use super::widgets::{ButtonStyle, backdrop, large_button};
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

pub(super) fn confirm_button(label: &'static str) -> impl Bundle {
    large_button(MenuCommand::Confirm, label, "Space  /  Start")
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
    spawn_quit(parent, button, "QUIT");
}

pub(super) fn spawn_quit<B: Bundle>(
    parent: &mut ChildSpawnerCommands,
    button: impl Fn(MenuCommand, &'static str, &'static str) -> B,
    label: &'static str,
) {
    if !cfg!(target_arch = "wasm32") {
        parent.spawn(button(MenuCommand::Quit, label, "Esc  /  Select"));
    }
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

pub(super) fn action_style(command: MenuCommand, ready: bool) -> ButtonStyle {
    match command {
        MenuCommand::Confirm | MenuCommand::Restart if !ready => ButtonStyle::Disabled,
        MenuCommand::Confirm => ButtonStyle::Active,
        _ => ButtonStyle::Normal,
    }
}
