use bevy::prelude::*;

use super::{character_color, character_label, widgets::*};
use crate::{
    input::{CreditsOpen, DeviceBinding, LobbyAssignments, LobbyMode, MenuCommand},
    model::PlayerId,
    player::PLAYER_SPRITE_SHEET_PATH,
    state::GameState,
    world::lifecycle::{LevelLifecycle, LevelLoadStatus},
};

#[derive(Component)]
struct Slot(PlayerId);

#[derive(Component)]
struct Prompt;

#[derive(Component)]
struct CreditsPanel;

/// Scales the lobby and credits together until the players leave the lobby.
pub(super) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(GameState::Lobby), spawn_menu)
        .add_systems(
            Update,
            (scale_menu, update_status, toggle_credits).run_if(in_state(GameState::Lobby)),
        )
        .add_systems(
            PostUpdate,
            update_buttons
                .before(bevy::ui::UiSystems::Prepare)
                .run_if(in_state(GameState::Lobby)),
        )
        .add_systems(OnExit(GameState::Lobby), reset_menu_scale);
}

/// Keeps the character visible while the lobby updates the player's device and readiness.
fn player_slot(player: PlayerId, sprite_sheet: Handle<Image>) -> impl Bundle {
    let character = player.character();
    (
        Node {
            width: px(356),
            height: px(112),
            border_radius: BorderRadius::all(px(8)),
            ..row(18.)
        },
        BackgroundColor(Color::srgba(0., 0.06, 0.04, 0.65)),
        children![
            portrait(player, sprite_sheet, 80.),
            (
                Node {
                    align_items: AlignItems::Start,
                    width: px(210),
                    ..column(6.)
                },
                children![
                    label(character_label(character), 23., character_color(character)),
                    (Slot(player), label("Waiting", 17., SAGE))
                ]
            )
        ],
    )
}

fn spawn_menu(mut commands: Commands, assets: Res<AssetServer>) {
    let sheet = assets.load(PLAYER_SPRITE_SHEET_PATH);
    commands
        .spawn((
            Name::new("Feature Maze start menu"),
            DespawnOnExit(GameState::Lobby),
            backdrop(),
        ))
        .with_children(|root| {
            root.spawn(title());
            root.spawn(controls_panel(sheet));
            root.spawn(row(16.)).with_children(spawn_footer);
            root.spawn(credits_overlay());
        });
}

fn title() -> impl Bundle {
    (
        column(2.),
        children![
            label(
                "L O C A L    C O - O P     /     2   P L A Y E R S",
                15.,
                GOLD
            ),
            (
                row(20.),
                children![
                    (label("FEATURE", 76., IVORY), TextShadow::default()),
                    (label("MAZE", 76., GOLD), TextShadow::default())
                ]
            )
        ],
    )
}

fn controls_panel(sheet: Handle<Image>) -> impl Bundle {
    (
        panel(),
        children![
            label("CHOOSE YOUR CONTROLS", 19., GOLD),
            (
                row(12.),
                children![
                    button(
                        MenuCommand::SelectMode(LobbyMode::TwoGamepads),
                        "Two gamepads",
                        "1  /  D-pad left"
                    ),
                    button(
                        MenuCommand::SelectMode(LobbyMode::GamepadAndKeyboard),
                        "Gamepad + keyboard",
                        "2  /  D-pad up"
                    ),
                    button(
                        MenuCommand::SelectMode(LobbyMode::TwoKeyboards),
                        "Shared keyboard",
                        "3  /  D-pad right"
                    )
                ]
            ),
            (
                row(20.),
                children![
                    player_slot(PlayerId::One, sheet.clone()),
                    player_slot(PlayerId::Two, sheet)
                ]
            ),
            (Prompt, label("Choose a control mode to begin", 17., IVORY)),
            large_button(MenuCommand::Confirm, "START GAME", "Space  /  Start")
        ],
    )
}

fn spawn_footer(footer: &mut ChildSpawnerCommands) {
    footer.spawn(button(MenuCommand::Credits, "Credits", "C  /  Y"));
    #[cfg(not(target_arch = "wasm32"))]
    footer.spawn(button(MenuCommand::Quit, "Quit", "Esc  /  Select"));
}

fn credits_overlay() -> impl Bundle {
    (
        CreditsPanel,
        Node {
            display: Display::None,
            ..backdrop_node()
        },
        BackgroundColor(Color::srgba(0., 0.035, 0.025, 0.89)),
        ZIndex(2),
        children![(
            panel(),
            children![
                label("CREDITS", 34., GOLD),
                label("Feature Maze   /   GameJam 26", 22., IVORY),
                (
                    Node {
                        display: Display::Grid,
                        grid_template_columns: RepeatedGridTrack::auto(2),
                        column_gap: px(40),
                        row_gap: px(18),
                        align_items: AlignItems::Start,
                        justify_items: JustifyItems::Center,
                        ..default()
                    },
                    children![
                        creator_credits(),
                        library_credits(),
                        (column(18.), children![graphics_credits(), music_credits()]),
                        sound_effect_credits()
                    ]
                ),
                button(MenuCommand::Back, "Back", "Esc  / B")
            ]
        )],
    )
}

fn creator_credits() -> impl Bundle {
    (
        column(5.),
        children![
            label("CREATED BY", 16., GOLD),
            label("Dennis Eisermann", 18., IVORY),
            label("Robert Jeutter", 18., IVORY)
        ],
    )
}

fn library_credits() -> impl Bundle {
    (
        column(5.),
        children![
            label("LIBRARIES", 16., GOLD),
            label("Engine   /   Bevy", 18., IVORY),
            label("Map integration   /   bevy_ecs_tiled", 18., IVORY),
            label("Input   /   bevy_enhanced_input", 18., IVORY)
        ],
    )
}

fn graphics_credits() -> impl Bundle {
    (
        column(5.),
        children![
            label("GRAPHICS", 16., GOLD),
            label("Sokoban tiles by Kenney (CC0)", 18., IVORY)
        ],
    )
}

fn music_credits() -> impl Bundle {
    (
        column(5.),
        children![
            label("MUSIC", 16., GOLD),
            label("Forest Frolic Loop by Kevin MacLeod (CC0)", 18., IVORY),
            label("Dirty shoes blues by Loyalty Freak Music (CC0)", 18., IVORY),
            label("Breath by HoliznaCC0 (CC0)", 18., IVORY),
            label("Make Love by HoliznaCC0 (CC0)", 18., IVORY),
        ],
    )
}

fn sound_effect_credits() -> impl Bundle {
    (
        column(5.),
        children![
            label("SOUND EFFECTS   /   FREESOUND", 16., GOLD),
            label("Fire 3 - Rpg by colorsCrimsonTears (CC0)", 17., IVORY),
            label(
                "Soft Magic Spell Cast Whoosh (Fantasy RPG) by Assetsmith (CC0)",
                17.,
                IVORY
            ),
            label("Heavy glass break 1 by LPHypeR (CC0)", 17., IVORY),
            label("Ping Sound Ricochet by GameAudio (CC0)", 17., IVORY),
            label("Magic Enchantment by GammaGool (CC0)", 17., IVORY),
            label("Power down - Rpg by colorsCrimsonTears (CC0)", 17., IVORY),
            label("Complete by Fupicat (CC0)", 17., IVORY),
            label("UI Button Click by el_boss (CC0)", 17., IVORY),
        ],
    )
}

fn toggle_credits(open: Res<CreditsOpen>, mut panel: Single<&mut Node, With<CreditsPanel>>) {
    if open.is_changed() {
        panel.display = if open.0 { Display::Flex } else { Display::None };
    }
}

fn update_status(
    lobby: Res<LobbyAssignments>,
    level: Res<LevelLifecycle>,
    mut slots: Query<(&Slot, &mut Text, &mut TextColor)>,
    mut prompt: Single<&mut Text, (With<Prompt>, Without<Slot>)>,
) {
    for (slot, mut text, mut color) in &mut slots {
        let binding = lobby.binding(slot.0);
        let status = match binding {
            Some(DeviceBinding::KeyboardWASD) => "Ready / WASD + F",
            Some(DeviceBinding::KeyboardArrows) => "Ready / Arrows + K",
            Some(DeviceBinding::Gamepad(_)) => "Ready / Gamepad",
            None => "Waiting",
        };
        if text.0 != status {
            text.0 = status.into();
            color.0 = if binding.is_some() { IVORY } else { SAGE };
        }
    }
    let hint = lobby_hint(&lobby, level.status);
    if prompt.0 != hint {
        prompt.0 = hint.into();
    }
}

fn lobby_hint(lobby: &LobbyAssignments, status: LevelLoadStatus) -> &'static str {
    if status == LevelLoadStatus::Failed {
        "Level failed to load. Check the log and retry."
    } else if lobby.is_ready() {
        "Both players ready"
    } else if lobby.mode.is_some() {
        "Press A on each gamepad to join"
    } else {
        "Choose a control mode to begin"
    }
}

fn update_buttons(lobby: Res<LobbyAssignments>, mut buttons: MenuButtons) {
    buttons.update(|command| button_style(command, &lobby));
}

fn button_style(command: MenuCommand, lobby: &LobbyAssignments) -> ButtonStyle {
    match command {
        MenuCommand::Confirm if !lobby.is_ready() => ButtonStyle::Disabled,
        MenuCommand::Confirm => ButtonStyle::Active,
        MenuCommand::SelectMode(mode) if lobby.mode == Some(mode) => ButtonStyle::Active,
        _ => ButtonStyle::Normal,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selection_and_readiness_control_highlighting() {
        let mut lobby = LobbyAssignments::default();
        let mode = MenuCommand::SelectMode(LobbyMode::TwoGamepads);
        assert_eq!(button_style(mode, &lobby), ButtonStyle::Active);
        assert_eq!(
            button_style(MenuCommand::Confirm, &lobby),
            ButtonStyle::Disabled
        );
        lobby.select_mode(LobbyMode::TwoKeyboards);
        assert_eq!(button_style(mode, &lobby), ButtonStyle::Normal);
        assert_eq!(
            button_style(MenuCommand::Confirm, &lobby),
            ButtonStyle::Active
        );
    }
}
