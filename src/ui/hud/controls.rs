use bevy::prelude::*;

use crate::{
    input::{DeviceBinding, InputMappings, LobbyAssignments, MovementTransform},
    model::PlayerId,
    state::{GameState, GameplaySet},
    ui::widgets::*,
};

#[derive(Component, PartialEq)]
struct ControlLabel(PlayerId, Control);

#[derive(PartialEq)]
enum Control {
    Cast,
    Device,
    Key(Dir2),
}

#[derive(Component)]
struct Arrow {
    player: PlayerId,
    move_direction: Dir2,
}

/// Keeps bindings current during pause so a replacement controller appears immediately.
pub(super) fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        update_controls
            .after(GameplaySet::Presentation)
            .run_if(in_state(GameState::Playing).or_else(in_state(GameState::Paused))),
    );
}

/// Reserves a keycap for the cast button on the player's current device.
pub(super) fn cast_key(player: PlayerId) -> impl Bundle {
    (
        row(7.),
        children![
            label("CAST", 15., SAGE),
            (
                keycap(),
                children![(ControlLabel(player, Control::Cast), label("", 15., GOLD))]
            )
        ],
    )
}

/// Places each keycap by desired movement. Its letter or arrow shows what to press.
pub(super) fn movement_cross(player: PlayerId) -> impl Bundle {
    let direction_key = |move_direction| {
        let key = ControlLabel(player, Control::Key(move_direction));
        (
            keycap(),
            children![
                (key, label("", 18., IVORY)),
                (
                    Arrow {
                        player,
                        move_direction
                    },
                    up_arrow()
                )
            ],
        )
    };
    (
        Node {
            width: px(96),
            ..column(3.)
        },
        children![
            direction_key(Dir2::NORTH),
            (
                row(3.),
                children![
                    direction_key(Dir2::WEST),
                    (
                        Node {
                            width: px(28),
                            ..row(0.)
                        },
                        children![label("+", 18., GOLD)]
                    ),
                    direction_key(Dir2::EAST)
                ]
            ),
            direction_key(Dir2::SOUTH),
            (ControlLabel(player, Control::Device), label("", 14., SAGE))
        ],
    )
}

/// Overlaps the stem and chevron to prevent seams at fractional HUD scales.
fn up_arrow() -> impl Bundle {
    (
        Node {
            width: px(16),
            height: px(16),
            ..row(0.)
        },
        children![
            (
                Node {
                    width: px(10),
                    height: px(10),
                    border: UiRect {
                        top: px(3),
                        left: px(3),
                        ..default()
                    },
                    ..default()
                },
                BorderColor::all(IVORY),
                UiTransform::from_rotation(Rot2::FRAC_PI_4)
            ),
            (
                Node {
                    position_type: PositionType::Absolute,
                    bottom: px(0),
                    width: px(4),
                    height: px(12),
                    ..default()
                },
                BackgroundColor(IVORY)
            )
        ],
    )
}

/// Returns the WASD key and angle in degrees clockwise from up for a desired cardinal move.
/// For example, a 90° counterclockwise mapping makes D (right) move the player up.
///
/// # Panics
/// Panics if the requested direction is not cardinal.
fn input_for_direction(mapping: MovementTransform, move_direction: Dir2) -> (&'static str, f32) {
    for (input, letter, arrow_degrees) in [
        (Vec2::Y, "W", 0.),
        (Vec2::NEG_X, "A", -90.),
        (Vec2::NEG_Y, "S", -180.),
        (Vec2::X, "D", 90.),
    ] {
        if mapping.apply(input) == move_direction.as_vec2() {
            return (letter, arrow_degrees);
        }
    }
    unreachable!("movement transforms permute the four cardinal directions")
}

/// Shows letters for WASD, arrows for cursor keys and gamepads, and dashes for vacant slots.
fn update_controls(
    assignments: Res<LobbyAssignments>,
    mappings: Res<InputMappings>,
    mut labels: Query<(&ControlLabel, &mut Text)>,
    mut arrows: Query<(&Arrow, &mut Node, &mut UiTransform)>,
) {
    if !assignments.is_changed() && !mappings.is_changed() {
        return;
    }
    for (ControlLabel(player, control), mut text) in &mut labels {
        let binding = assignments.binding(*player);
        let (device_label, cast_label) = match binding {
            Some(DeviceBinding::KeyboardWASD) => ("WASD", "F"),
            Some(DeviceBinding::KeyboardArrows) => ("ARROWS", "K"),
            Some(DeviceBinding::Gamepad(_)) => ("STICK/D-PAD", "A"),
            None => ("OFFLINE", "-"),
        };
        let label = match control {
            Control::Cast => cast_label,
            Control::Device => device_label,
            Control::Key(move_direction) => match binding {
                Some(DeviceBinding::KeyboardWASD) => {
                    input_for_direction(mappings.movement(*player), *move_direction).0
                }
                None => "-",
                _ => "",
            },
        };
        if text.0 != label {
            text.0 = label.into();
        }
    }
    for (arrow, mut node, mut transform) in &mut arrows {
        match assignments.binding(arrow.player) {
            Some(DeviceBinding::KeyboardArrows | DeviceBinding::Gamepad(_)) => {
                let (_, arrow_degrees) =
                    input_for_direction(mappings.movement(arrow.player), arrow.move_direction);
                node.display = Display::Flex;
                transform.rotation = Rot2::degrees(arrow_degrees);
            }
            _ => node.display = Display::None,
        }
    }
}

#[cfg(test)]
const CROSS_DIRECTIONS: [Dir2; 4] = [Dir2::NORTH, Dir2::WEST, Dir2::SOUTH, Dir2::EAST];

/// Reads the up, left, down and right keycaps in that order. Arrow keycaps have empty text.
#[cfg(test)]
pub(crate) fn movement_labels(world: &mut World, player: PlayerId) -> [&str; 4] {
    let mut labels = world.query::<(&ControlLabel, &Text)>();
    CROSS_DIRECTIONS.map(|direction| {
        let key = ControlLabel(player, Control::Key(direction));
        let (_, text) = labels
            .iter(world)
            .find(|(label, _)| **label == key)
            .expect("each player has a keycap for every direction");
        text.0.as_str()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::LobbyMode;

    #[test]
    fn cross_maps_up_left_down_right_to_physical_inputs() {
        use MovementTransform::*;
        for (transform, expected) in [
            (Identity, ["W", "A", "S", "D"]),
            (InvertX, ["W", "D", "S", "A"]),
            (InvertY, ["S", "A", "W", "D"]),
            (Rotate90, ["D", "W", "A", "S"]),
            (Rotate180, ["S", "D", "W", "A"]),
            (Rotate270, ["A", "S", "D", "W"]),
        ] {
            assert_eq!(
                CROSS_DIRECTIONS.map(|direction| input_for_direction(transform, direction).0),
                expected,
                "{transform:?}"
            );
        }
    }

    /// Reads rotations in the same order as `movement_labels`, with `None` for hidden arrows.
    fn visible_arrows(world: &mut World, player: PlayerId) -> [Option<Rot2>; 4] {
        let mut arrows = world.query::<(&Arrow, &Node, &UiTransform)>();
        CROSS_DIRECTIONS.map(|direction| {
            let (_, node, transform) = arrows
                .iter(world)
                .find(|(arrow, ..)| arrow.player == player && arrow.move_direction == direction)
                .expect("each keycap has an arrow");
            (node.display == Display::Flex).then_some(transform.rotation)
        })
    }

    #[test]
    fn keycaps_follow_transforms_and_device_changes() {
        let mut app = App::new();
        app.init_resource::<LobbyAssignments>()
            .init_resource::<InputMappings>()
            .add_systems(Update, update_controls);
        for player in PlayerId::ALL {
            app.world_mut().spawn(movement_cross(player));
            app.world_mut().spawn(cast_key(player));
        }
        app.world_mut()
            .resource_mut::<LobbyAssignments>()
            .select_mode(LobbyMode::TwoKeyboards);
        app.world_mut()
            .resource_mut::<InputMappings>()
            .set_movement(PlayerId::Two, MovementTransform::Rotate90);
        app.update();
        assert_eq!(
            movement_labels(app.world_mut(), PlayerId::One),
            ["W", "A", "S", "D"]
        );
        assert_eq!(movement_labels(app.world_mut(), PlayerId::Two), [""; 4]);
        assert_eq!(visible_arrows(app.world_mut(), PlayerId::One), [None; 4]);
        assert_eq!(
            visible_arrows(app.world_mut(), PlayerId::Two),
            [90., 0., -90., -180.].map(|degrees| Some(Rot2::degrees(degrees)))
        );

        let mut assignments = app.world_mut().resource_mut::<LobbyAssignments>();
        assignments.select_mode(LobbyMode::GamepadAndKeyboard);
        assignments.join_gamepad(Entity::PLACEHOLDER);
        app.world_mut()
            .resource_mut::<InputMappings>()
            .set_movement(PlayerId::One, MovementTransform::Rotate180);
        app.update();
        assert_eq!(movement_labels(app.world_mut(), PlayerId::One), [""; 4]);
        let mut labels = app.world_mut().query::<(&ControlLabel, &Text)>();
        let cast = ControlLabel(PlayerId::One, Control::Cast);
        assert!(
            labels
                .iter(app.world())
                .any(|(label, text)| *label == cast && text.0 == "A")
        );
        assert_eq!(
            visible_arrows(app.world_mut(), PlayerId::One),
            [-180., 90., 0., -90.].map(|degrees| Some(Rot2::degrees(degrees)))
        );
    }
}
