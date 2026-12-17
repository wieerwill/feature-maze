use bevy::{picking::hover::PickingInteraction, prelude::*, window::PrimaryWindow};

use super::{character_color, character_label};
use crate::{
    input::{CreditsOpen, DeviceBinding, LobbyAssignments, LobbyMode, MenuCommand},
    model::PlayerId,
    player::PLAYER_SPRITE_SHEET_PATH,
    state::GameState,
    world::lifecycle::{LevelLifecycle, LevelLoadStatus},
};

const GOLD: Color = Color::srgb_u8(244, 202, 119);
const IVORY: Color = Color::srgb_u8(255, 247, 218);
const SAGE: Color = Color::srgb_u8(187, 211, 194);
const INK: Color = Color::srgb_u8(13, 33, 30);
const EDGE: Color = Color::srgb_u8(83, 113, 92);
const LEAF: Color = Color::srgb_u8(32, 63, 53);

const ACTIVE: Color = Color::srgb_u8(35, 104, 76);
const DISABLED: Color = Color::srgb_u8(48, 57, 55);

#[derive(Component)]
struct Slot(PlayerId);

#[derive(Component)]
struct Prompt;

#[derive(Component)]
struct CreditsPanel;

pub fn plugin(app: &mut App) {
    app.add_observer(click_button)
        .add_systems(OnEnter(GameState::Lobby), spawn_menu)
        .add_systems(
            Update,
            (scale_menu, update_buttons, update_status, toggle_credits)
                .run_if(in_state(GameState::Lobby)),
        )
        .add_systems(OnExit(GameState::Lobby), |mut scale: ResMut<UiScale>| {
            *scale = UiScale::default();
        });
}

fn scale_menu(window: Single<&Window, With<PrimaryWindow>>, mut scale: ResMut<UiScale>) {
    let factor = (window.width() / 1280.).min(window.height() / 720.);
    if factor > 0. && scale.0 != factor {
        scale.0 = factor;
    }
}

fn click_button(
    click: On<PointerClick>,
    buttons: Query<&MenuCommand, With<PickingInteraction>>,
    mut clicks: MessageWriter<MenuCommand>,
) {
    if click.button == PointerButton::Primary
        && let Ok(command) = buttons.get(click.entity)
    {
        clicks.write(*command);
    }
}

fn label(value: &str, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(value),
        TextFont::from_font_size(size),
        TextColor(color),
        Pickable::IGNORE,
    )
}

fn column(gap: f32) -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        row_gap: px(gap),
        ..default()
    }
}

fn row(gap: f32) -> Node {
    Node {
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        column_gap: px(gap),
        ..default()
    }
}

fn button(command: MenuCommand, name: &'static str, shortcut: &'static str) -> impl Bundle {
    let (width, height, size) = match command {
        MenuCommand::Confirm => (356, 70, 25.),
        MenuCommand::Credits | MenuCommand::Back | MenuCommand::Quit => (188, 54, 17.),
        _ => (236, 76, 19.),
    };
    (
        Name::new(name),
        command,
        PickingInteraction::None,
        Node {
            width: px(width),
            height: px(height),
            border: UiRect::all(px(2)),
            border_radius: BorderRadius::all(px(8)),
            ..column(3.)
        },
        BorderColor::all(EDGE),
        BackgroundColor(LEAF),
        children![label(name, size, IVORY), label(shortcut, 14., SAGE)],
    )
}

fn player_slot(player: PlayerId, image: Handle<Image>) -> impl Bundle {
    let y = if player == PlayerId::One { 0. } else { 32. };
    let kind = player.character();
    (
        Node {
            width: px(356),
            height: px(112),
            border_radius: BorderRadius::all(px(8)),
            ..row(18.)
        },
        BackgroundColor(Color::srgba(0., 0.06, 0.04, 0.65)),
        children![
            (
                Node {
                    width: px(80),
                    height: px(80),
                    ..default()
                },
                ImageNode {
                    image,
                    rect: Some(Rect::new(0., y, 32., y + 32.)),
                    ..default()
                }
            ),
            (
                Node {
                    align_items: AlignItems::Start,
                    width: px(210),
                    ..column(6.)
                },
                children![
                    label(character_label(kind), 23., character_color(kind)),
                    (Slot(player), label("Waiting", 17., SAGE))
                ]
            )
        ],
    )
}

fn spawn_menu(mut commands: Commands, assets: Res<AssetServer>) {
    let sheet = assets.load(PLAYER_SPRITE_SHEET_PATH);
    let backdrop = Node {
        width: percent(100),
        height: percent(100),
        position_type: PositionType::Absolute,
        ..column(22.)
    };
    let panel = Node {
        padding: UiRect::axes(px(34), px(24)),
        border: UiRect::all(px(2)),
        border_radius: BorderRadius::all(px(16)),
        ..column(18.)
    };
    commands
        .spawn((
            Name::new("Feature Maze start menu"),
            DespawnOnExit(GameState::Lobby),
            backdrop.clone(),
            BackgroundColor(Color::srgba(0.01, 0.065, 0.055, 0.62)),
        ))
        .with_children(|root| {
            root.spawn(title());
            root.spawn(controls_panel(panel.clone(), sheet));
            root.spawn(row(16.)).with_children(spawn_footer);
            root.spawn(credits_overlay(backdrop, panel));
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

fn controls_panel(panel: Node, sheet: Handle<Image>) -> impl Bundle {
    (
        panel,
        BackgroundColor(INK),
        BorderColor::all(GOLD),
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
            button(MenuCommand::Confirm, "START GAME", "Space  /  Start")
        ],
    )
}

fn spawn_footer(footer: &mut ChildSpawnerCommands) {
    footer.spawn(button(MenuCommand::Credits, "Credits", "C  /  Y"));
    #[cfg(not(target_arch = "wasm32"))]
    footer.spawn(button(MenuCommand::Quit, "Quit", "Esc  /  Select"));
}

fn credits_overlay(backdrop: Node, panel: Node) -> impl Bundle {
    (
        CreditsPanel,
        Node {
            display: Display::None,
            ..backdrop
        },
        BackgroundColor(Color::srgba(0., 0.035, 0.025, 0.89)),
        ZIndex(2),
        children![(
            panel,
            BackgroundColor(INK),
            BorderColor::all(GOLD),
            children![
                label("CREDITS", 34., GOLD),
                label("Feature Maze   /   GameJam 26", 22., IVORY),
                (
                    column(5.),
                    children![
                        label("CREATED BY", 16., GOLD),
                        label("Dennis Eisermann & Robert Jeutter", 21., IVORY)
                    ]
                ),
                (
                    column(5.),
                    children![
                        label("LIBRARIES", 16., GOLD),
                        label("Engine   /   Bevy", 18., IVORY),
                        label("Map integration   /   bevy_ecs_tiled", 18., IVORY),
                        label("Input   /   bevy_enhanced_input", 18., IVORY)
                    ]
                ),
                (
                    column(5.),
                    children![
                        label("GRAPHICS", 16., GOLD),
                        label("Sokoban tiles by Kenney (CC0)", 18., IVORY)
                    ]
                ),
                (
                    column(5.),
                    children![
                        label("MUSIC", 16., GOLD),
                        label("Forest Frolic Loop by Kevin MacLeod (CC0)", 18., IVORY),
                        label("Dirty shoes blues by Loyalty Freak Music (CC0)", 18., IVORY),
                        label("Breath by HoliznaCC0 (CC0)", 18., IVORY),
                        label("Make Love by HoliznaCC0 (CC0)", 18., IVORY),
                    ]
                ),
                button(MenuCommand::Back, "Back", "Esc  / B")
            ]
        )],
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

fn update_buttons(
    time: Res<Time<Real>>,
    lobby: Res<LobbyAssignments>,
    mut buttons: Query<(
        &MenuCommand,
        &PickingInteraction,
        &mut BackgroundColor,
        &mut BorderColor,
    )>,
) {
    let blend = 1. - (-20. * time.delta_secs()).exp();
    for (command, interaction, mut fill, mut border) in &mut buttons {
        let (target, edge) = button_colors(*command, *interaction, &lobby);
        border.set_if_neq(BorderColor::all(edge));
        fill.0 = fill.0.mix(&target, blend);
    }
}

fn button_colors(
    command: MenuCommand,
    interaction: PickingInteraction,
    lobby: &LobbyAssignments,
) -> (Color, Color) {
    let active = match command {
        MenuCommand::Confirm if !lobby.is_ready() => return (DISABLED, EDGE),
        MenuCommand::Confirm => true,
        MenuCommand::SelectMode(mode) => lobby.mode == Some(mode),
        _ => false,
    };
    let base = if active { ACTIVE } else { LEAF };
    match interaction {
        PickingInteraction::Pressed => (INK, GOLD),
        PickingInteraction::Hovered => (base.mix(&GOLD, 0.22), GOLD),
        PickingInteraction::None => (base, if active { GOLD } else { EDGE }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selection_and_readiness_control_highlighting() {
        let mut lobby = LobbyAssignments::default();
        let mode = MenuCommand::SelectMode(LobbyMode::TwoGamepads);
        assert_eq!(
            button_colors(mode, PickingInteraction::None, &lobby),
            (ACTIVE, GOLD)
        );
        for interaction in [
            PickingInteraction::None,
            PickingInteraction::Hovered,
            PickingInteraction::Pressed,
        ] {
            assert_eq!(
                button_colors(MenuCommand::Confirm, interaction, &lobby),
                (DISABLED, EDGE)
            );
        }
        lobby.select_mode(LobbyMode::TwoKeyboards);
        assert_eq!(
            button_colors(mode, PickingInteraction::None, &lobby),
            (LEAF, EDGE)
        );
        assert_eq!(
            button_colors(MenuCommand::Confirm, PickingInteraction::None, &lobby),
            (ACTIVE, GOLD)
        );
    }
}
