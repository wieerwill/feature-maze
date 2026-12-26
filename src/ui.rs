mod hud;
mod pause_menu;
mod run_menu;
mod start_menu;
mod victory;
mod widgets;

use crate::model::CharacterKind;
use bevy::prelude::*;

pub use hud::HudPlugin;
#[cfg(test)]
pub(crate) use hud::movement_labels;

/// Connects the lobby, pause and victory menus to the same button handling and styling.
pub fn menus(app: &mut App) {
    app.add_plugins((
        widgets::plugin,
        start_menu::plugin,
        pause_menu::plugin,
        victory::plugin,
    ));
}

fn character_label(character: CharacterKind) -> &'static str {
    match character {
        CharacterKind::Witch => "WITCH",
        CharacterKind::Druid => "DRUID",
    }
}

/// Uses the character's starting color even after the players exchange spells.
fn character_color(character: CharacterKind) -> Color {
    match character {
        CharacterKind::Witch => widgets::FIRE_RED,
        CharacterKind::Druid => widgets::FIRE_BLUE,
    }
}
