use bevy::{picking::hover::PickingInteraction, prelude::*, ui::UiSystems};

use crate::{
    input::{LobbyAssignments, LobbyMode, MenuCommand, PauseStatus},
    model::PlayerId,
    state::GameState,
};

pub(super) const DESIGN_SIZE: Vec2 = Vec2::new(1280., 720.);
pub(super) const FIRE_RED: Color = Color::srgb(1., 0.4, 0.35);
pub(super) const FIRE_BLUE: Color = Color::srgb(0.42, 0.68, 1.);
pub(super) const GOLD: Color = Color::srgb_u8(244, 202, 119);
pub(super) const IVORY: Color = Color::srgb_u8(255, 247, 218);
pub(super) const SAGE: Color = Color::srgb_u8(187, 211, 194);
const INK: Color = Color::srgb_u8(13, 33, 30);
const EDGE: Color = Color::srgb_u8(83, 113, 92);
const LEAF: Color = Color::srgb_u8(32, 63, 53);

const ACTIVE: Color = Color::srgb_u8(35, 104, 76);
const DISABLED: Color = Color::srgb_u8(48, 57, 55);

pub(super) fn plugin(app: &mut App) {
    app.add_observer(click_button)
        .add_systems(PostUpdate, update_buttons.before(UiSystems::Prepare));
}

/// Returns the largest uniform scale that keeps the entire design canvas in the window.
pub(super) fn menu_scale(window: &Window) -> f32 {
    (window.width() / DESIGN_SIZE.x).min(window.height() / DESIGN_SIZE.y)
}

pub(super) fn backdrop_node() -> Node {
    Node {
        width: percent(100),
        height: percent(100),
        position_type: PositionType::Absolute,
        ..column(22.)
    }
}

pub(super) fn backdrop() -> impl Bundle {
    (
        backdrop_node(),
        BackgroundColor(Color::srgba(0.01, 0.065, 0.055, 0.62)),
    )
}

/// Keeps menu contents at their design size so the whole menu scales as a unit.
pub(super) fn panel() -> impl Bundle {
    framed_panel(Node {
        padding: UiRect::axes(px(34), px(24)),
        border: UiRect::all(px(2)),
        border_radius: BorderRadius::all(px(16)),
        flex_shrink: 0.,
        ..column(18.)
    })
}

/// Shares the menu and HUD colors while leaving border dimensions to the caller.
fn framed_panel(node: Node) -> impl Bundle {
    (node, BackgroundColor(INK), BorderColor::all(GOLD))
}

/// Positions a panel independently of its siblings and lets pointer input pass through.
pub(super) fn hud_panel(layout: Node) -> impl Bundle {
    (
        framed_panel(Node {
            position_type: PositionType::Absolute,
            padding: UiRect::axes(px(14), px(8)),
            border: UiRect::all(px(2)),
            border_radius: BorderRadius::all(px(10)),
            ..layout
        }),
        Pickable::IGNORE,
    )
}

/// Gives letters and arrows the same minimum width while allowing wider labels.
pub(super) fn keycap() -> impl Bundle {
    (
        Node {
            min_width: px(28),
            height: px(26),
            padding: UiRect::horizontal(px(4)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(5)),
            ..row(0.)
        },
        BorderColor::all(EDGE),
        BackgroundColor(LEAF),
        Pickable::IGNORE,
    )
}

/// Crops the idle frame from the player's sprite row and scales it to the requested UI size.
pub(super) fn portrait(player: PlayerId, sprite_sheet: Handle<Image>, size: f32) -> impl Bundle {
    let row_top = if player == PlayerId::One { 0. } else { 32. };
    (
        Node {
            width: px(size),
            height: px(size),
            ..default()
        },
        ImageNode {
            image: sprite_sheet,
            rect: Some(Rect::new(0., row_top, 32., row_top + 32.)),
            ..default()
        },
        Pickable::IGNORE,
    )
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

pub(super) fn label(value: &str, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(value),
        TextFont::from_font_size(size),
        TextColor(color),
        Pickable::IGNORE,
    )
}

pub(super) fn column(gap: f32) -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        row_gap: px(gap),
        ..default()
    }
}

pub(super) fn row(gap: f32) -> Node {
    Node {
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        column_gap: px(gap),
        ..default()
    }
}

pub(super) fn large_button(
    command: MenuCommand,
    name: &'static str,
    shortcut: &'static str,
) -> impl Bundle {
    sized_button(command, name, shortcut, (356., 70., 25.))
}

pub(super) fn button(
    command: MenuCommand,
    name: &'static str,
    shortcut: &'static str,
) -> impl Bundle {
    let dimensions = match command {
        MenuCommand::SelectMode(_) => (236., 76., 19.),
        _ => (188., 54., 17.),
    };
    sized_button(command, name, shortcut, dimensions)
}

fn sized_button(
    command: MenuCommand,
    name: &'static str,
    shortcut: &'static str,
    (width, height, size): (f32, f32, f32),
) -> impl Bundle {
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

fn update_buttons(
    time: Res<Time<Real>>,
    lobby: Res<LobbyAssignments>,
    pause: Res<PauseStatus>,
    state: Res<State<GameState>>,
    mut buttons: Query<(
        &MenuCommand,
        &PickingInteraction,
        &mut BackgroundColor,
        &mut BorderColor,
    )>,
) {
    let ready = match state.get() {
        GameState::Lobby => lobby.is_ready(),
        GameState::Paused => *pause == PauseStatus::Ready,
        _ => return,
    };
    let blend = 1. - (-20. * time.delta_secs()).exp();
    for (command, interaction, mut fill, mut border) in &mut buttons {
        let (target, edge) = button_colors(*command, *interaction, ready, lobby.mode);
        border.set_if_neq(BorderColor::all(edge));
        fill.0 = fill.0.mix(&target, blend);
    }
}

fn button_colors(
    command: MenuCommand,
    interaction: PickingInteraction,
    ready: bool,
    selected: Option<LobbyMode>,
) -> (Color, Color) {
    let active = match command {
        MenuCommand::Confirm | MenuCommand::Restart if !ready => return (DISABLED, EDGE),
        MenuCommand::Confirm => true,
        MenuCommand::SelectMode(mode) => selected == Some(mode),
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
            button_colors(mode, PickingInteraction::None, lobby.is_ready(), lobby.mode),
            (ACTIVE, GOLD)
        );
        for interaction in [
            PickingInteraction::None,
            PickingInteraction::Hovered,
            PickingInteraction::Pressed,
        ] {
            assert_eq!(
                button_colors(
                    MenuCommand::Confirm,
                    interaction,
                    lobby.is_ready(),
                    lobby.mode
                ),
                (DISABLED, EDGE)
            );
        }
        lobby.select_mode(LobbyMode::TwoKeyboards);
        assert_eq!(
            button_colors(mode, PickingInteraction::None, lobby.is_ready(), lobby.mode),
            (LEAF, EDGE)
        );
        assert_eq!(
            button_colors(
                MenuCommand::Confirm,
                PickingInteraction::None,
                lobby.is_ready(),
                lobby.mode
            ),
            (ACTIVE, GOLD)
        );
    }
}
