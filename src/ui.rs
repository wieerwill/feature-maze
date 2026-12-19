mod pause_menu;
mod start_menu;
mod widgets;

use bevy::prelude::*;

use crate::{
    abilities::AbilityResources,
    input::{DeviceBinding, InputMappings, LobbyAssignments, MovementTransform},
    level_timer::{LevelTimer, RunTimer},
    model::{AbilityKind, AbilitySlot, AbilitySlots, CharacterKind, PlayerId, PlayerIdentity},
    state::{GameState, GameplaySet},
};

const HUD_PANEL_WIDTH_PERCENT: f32 = 42.0;
const HUD_PANEL_MARGIN_PERCENT: f32 = 2.0;
const HUD_PANEL_MAX_WIDTH: f32 = 432.0;
const TIMER_WARNING_SECONDS: f32 = 10.0;

#[derive(Component)]
struct PlayerHud;

#[derive(Component)]
struct TimerPanel;

#[derive(Component)]
struct LevelTimerText;

#[derive(Component)]
struct RunTimerText;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum HudLineKind {
    Character,
    Ability,
    Mana,
    Movement,
    Actions,
}

#[derive(Component)]
struct HudLine {
    player: PlayerId,
    kind: HudLineKind,
}

pub fn menus(app: &mut App) {
    app.add_plugins((widgets::plugin, start_menu::plugin, pause_menu::plugin));
}

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LevelTimer>()
            .add_systems(Startup, (spawn_player_huds, spawn_timer_hud))
            .add_systems(
                Update,
                (
                    update_hud_visibility,
                    update_timer_hud.after(GameplaySet::AbilityResolution),
                ),
            )
            .add_systems(
                Update,
                update_player_huds
                    .in_set(GameplaySet::CameraAndHud)
                    .run_if(in_state(GameState::Playing)),
            );
    }
}

fn spawn_timer_hud(mut commands: Commands) {
    commands.spawn((
        Name::new("timer HUD"),
        TimerPanel,
        Node {
            position_type: PositionType::Absolute,
            right: percent(HUD_PANEL_MARGIN_PERCENT),
            top: percent(HUD_PANEL_MARGIN_PERCENT),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::FlexEnd,
            padding: UiRect::axes(px(12), px(6)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.05, 0.07, 0.08, 0.92)),
        Visibility::Hidden,
        ZIndex(100),
        children![
            (
                LevelTimerText,
                Text::new("COUNTDOWN 0:00"),
                TextFont::from_font_size(22.0),
                TextColor(Color::srgb(0.96, 0.96, 0.9)),
            ),
            (
                RunTimerText,
                Text::new("TOTAL 0:00"),
                TextFont::from_font_size(22.0),
                TextColor(Color::srgb(0.96, 0.96, 0.9)),
            ),
        ],
    ));
}

fn update_timer_hud(
    state: Res<State<GameState>>,
    timer: Res<LevelTimer>,
    run: Res<RunTimer>,
    mut panel: Single<&mut Visibility, With<TimerPanel>>,
    mut countdown: Single<(&mut Node, &mut Text, &mut TextColor), With<LevelTimerText>>,
    mut total: Single<&mut Text, (With<RunTimerText>, Without<LevelTimerText>)>,
) {
    if !matches!(*state.get(), GameState::Playing | GameState::Paused) {
        **panel = Visibility::Hidden;
        return;
    }
    **panel = Visibility::Visible;
    total.set_if_neq(Text::new(format_total(run.elapsed.as_secs())));
    let Some(remaining) = timer.remaining_seconds() else {
        countdown.0.display = Display::None;
        return;
    };
    countdown.0.display = Display::Flex;
    countdown.1.set_if_neq(Text::new(format_time(remaining)));
    *countdown.2 = TextColor(if remaining <= TIMER_WARNING_SECONDS {
        Color::srgb(1.0, 0.35, 0.3)
    } else {
        Color::srgb(0.96, 0.96, 0.9)
    });
}

pub(crate) fn format_total(seconds: u64) -> String {
    if seconds >= 3600 {
        format!(
            "TOTAL {}:{:02}:{:02}",
            seconds / 3600,
            seconds / 60 % 60,
            seconds % 60
        )
    } else {
        format!("TOTAL {}:{:02}", seconds / 60, seconds % 60)
    }
}

fn format_time(remaining_seconds: f32) -> String {
    let seconds = remaining_seconds.ceil() as u32;
    format!("COUNTDOWN {}:{:02}", seconds / 60, seconds % 60)
}

fn spawn_player_huds(mut commands: Commands) {
    for player in PlayerId::ALL {
        let (left, right) = match player {
            PlayerId::One => (percent(HUD_PANEL_MARGIN_PERCENT), Val::Auto),
            PlayerId::Two => (Val::Auto, percent(HUD_PANEL_MARGIN_PERCENT)),
        };
        let character = player.character();
        let title = character_label(character);

        commands.spawn((
            Name::new(format!("{} HUD", title.to_lowercase())),
            PlayerHud,
            Node {
                position_type: PositionType::Absolute,
                left,
                right,
                bottom: percent(HUD_PANEL_MARGIN_PERCENT),
                width: percent(HUD_PANEL_WIDTH_PERCENT),
                max_width: px(HUD_PANEL_MAX_WIDTH),
                flex_direction: FlexDirection::Column,
                row_gap: px(3),
                padding: UiRect::all(px(10)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.05, 0.07, 0.08, 0.92)),
            Visibility::Hidden,
            ZIndex(100),
            children![
                (
                    HudLine {
                        player,
                        kind: HudLineKind::Character,
                    },
                    Text::new(title),
                    TextFont::from_font_size(16.0),
                    TextColor(character_color(character)),
                ),
                (
                    HudLine {
                        player,
                        kind: HudLineKind::Ability,
                    },
                    Text::new("Ability: RED FIREBALL"),
                    TextFont::from_font_size(13.0),
                    TextColor(Color::srgb(1.0, 0.4, 0.35)),
                ),
                (
                    HudLine {
                        player,
                        kind: HudLineKind::Mana,
                    },
                    Text::new("Mana: 100%"),
                    TextFont::from_font_size(13.0),
                    TextColor(Color::srgb(0.96, 0.96, 0.9)),
                ),
                (
                    HudLine {
                        player,
                        kind: HudLineKind::Movement,
                    },
                    Text::new("Move: unavailable"),
                    TextFont::from_font_size(13.0),
                    TextColor(Color::srgb(0.96, 0.96, 0.9)),
                ),
                (
                    HudLine {
                        player,
                        kind: HudLineKind::Actions,
                    },
                    Text::new("Actions: unavailable"),
                    TextFont::from_font_size(13.0),
                    TextColor(Color::srgb(0.96, 0.96, 0.9)),
                ),
            ],
        ));
    }
}

fn update_hud_visibility(
    state: Res<State<GameState>>,
    mut panels: Query<&mut Visibility, With<PlayerHud>>,
) {
    let visible = matches!(*state.get(), GameState::Playing | GameState::Paused);
    for mut visibility in &mut panels {
        *visibility = if visible {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}

fn update_player_huds(
    assignments: Res<LobbyAssignments>,
    mappings: Res<InputMappings>,
    players: Query<(&PlayerIdentity, &AbilitySlots, &AbilityResources)>,
    mut lines: Query<(&HudLine, &mut Text, &mut TextColor)>,
) {
    for (line, mut text, mut text_color) in &mut lines {
        let Some((identity, slots, resources)) = players
            .iter()
            .find(|(identity, _, _)| identity.player_id() == line.player)
        else {
            continue;
        };
        let binding = assignments.binding(line.player);
        let (value, color) = match line.kind {
            HudLineKind::Character => (
                character_label(identity.character()).to_owned(),
                character_color(identity.character()),
            ),
            HudLineKind::Ability => ability_label(slots.get(AbilitySlot::One)),
            HudLineKind::Mana => (
                format!("Mana: {:.0}%", resources.mana_percent),
                Color::srgb(0.96, 0.96, 0.9),
            ),
            HudLineKind::Movement => (
                movement_line(binding, mappings.movement(line.player)),
                Color::srgb(0.96, 0.96, 0.9),
            ),
            HudLineKind::Actions => (action_line(binding), Color::srgb(0.96, 0.96, 0.9)),
        };
        *text = Text::new(value);
        *text_color = TextColor(color);
    }
}

fn character_label(character: CharacterKind) -> &'static str {
    match character {
        CharacterKind::Witch => "WITCH",
        CharacterKind::Druid => "DRUID",
    }
}

fn character_color(character: CharacterKind) -> Color {
    match character {
        CharacterKind::Witch => Color::srgb(1.0, 0.4, 0.35),
        CharacterKind::Druid => Color::srgb(0.42, 0.68, 1.0),
    }
}

fn ability_label(ability: Option<AbilityKind>) -> (String, Color) {
    match ability {
        Some(AbilityKind::RedFireball) => (
            "Ability: RED FIREBALL".to_owned(),
            Color::srgb(1.0, 0.4, 0.35),
        ),
        Some(AbilityKind::BlueFireball) => (
            "Ability: BLUE FIREBALL".to_owned(),
            Color::srgb(0.42, 0.68, 1.0),
        ),
        None => ("Ability: EMPTY".to_owned(), Color::srgb(0.96, 0.96, 0.9)),
    }
}

fn movement_line(binding: Option<DeviceBinding>, transform: MovementTransform) -> String {
    let (device, keys) = match binding {
        Some(DeviceBinding::KeyboardWASD) => ("WASD", ["W", "A", "S", "D"]),
        Some(DeviceBinding::KeyboardArrows) => ("Arrows", ["^", "<", "v", ">"]),
        Some(DeviceBinding::Gamepad(_)) => ("Stick/D-pad", ["^", "<", "v", ">"]),
        None => return "Move: unavailable".to_owned(),
    };
    let directions = [Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y, Vec2::X];
    let mut keys_by_output = [""; 4];
    for (key, direction) in keys.into_iter().zip(directions) {
        keys_by_output[output_index(transform.apply(direction))] = key;
    }
    let [up, left, down, right] = keys_by_output;
    format!("Move {device}: Up: {up} Left: {left} Down: {down} Right: {right}")
}

fn output_index(direction: Vec2) -> usize {
    if direction.y > 0.0 {
        0
    } else if direction.x < 0.0 {
        1
    } else if direction.y < 0.0 {
        2
    } else {
        3
    }
}

fn action_line(binding: Option<DeviceBinding>) -> String {
    let cast = match binding {
        Some(DeviceBinding::KeyboardWASD) => "F",
        Some(DeviceBinding::KeyboardArrows) => "K",
        Some(DeviceBinding::Gamepad(_)) => "South",
        None => return "Actions: unavailable".to_owned(),
    };
    format!("Cast: {cast}")
}

#[cfg(test)]
mod tests {
    use bevy::prelude::*;

    use super::{
        HUD_PANEL_MARGIN_PERCENT, HUD_PANEL_MAX_WIDTH, HUD_PANEL_WIDTH_PERCENT, HudLine,
        HudLineKind, ability_label, action_line, format_time, movement_line, update_player_huds,
    };
    use crate::{
        abilities::AbilityResources,
        input::{DeviceBinding, InputMappings, LobbyAssignments, LobbyMode, MovementTransform},
        model::{AbilityKind, AbilitySlots, GameTuning, PlayerId, PlayerIdentity},
    };

    #[test]
    fn movement_text_shows_all_wasd_outputs_for_each_transform() {
        assert_eq!(
            movement_line(
                Some(DeviceBinding::KeyboardWASD),
                MovementTransform::Identity,
            ),
            "Move WASD: Up: W Left: A Down: S Right: D"
        );
        assert_eq!(
            movement_line(
                Some(DeviceBinding::KeyboardWASD),
                MovementTransform::Rotate90,
            ),
            "Move WASD: Up: D Left: W Down: A Right: S"
        );
    }

    #[test]
    fn movement_text_labels_arrow_and_gamepad_controls() {
        assert_eq!(
            movement_line(
                Some(DeviceBinding::KeyboardArrows),
                MovementTransform::InvertY,
            ),
            "Move Arrows: Up: v Left: < Down: ^ Right: >"
        );
        assert_eq!(
            movement_line(
                Some(DeviceBinding::Gamepad(Entity::PLACEHOLDER)),
                MovementTransform::Identity,
            ),
            "Move Stick/D-pad: Up: ^ Left: < Down: v Right: >"
        );
    }

    #[test]
    fn action_text_shows_only_cast_for_each_input_mode() {
        assert_eq!(action_line(Some(DeviceBinding::KeyboardWASD)), "Cast: F");
        assert_eq!(action_line(Some(DeviceBinding::KeyboardArrows)), "Cast: K");
        assert_eq!(
            action_line(Some(DeviceBinding::Gamepad(Entity::PLACEHOLDER))),
            "Cast: South"
        );
        assert_eq!(action_line(None), "Actions: unavailable");
    }

    #[test]
    fn ability_display_uses_a_color_and_an_explicit_label() {
        let (red_label, red_color) = ability_label(Some(AbilityKind::RedFireball));
        let (blue_label, blue_color) = ability_label(Some(AbilityKind::BlueFireball));

        assert_eq!(red_label, "Ability: RED FIREBALL");
        assert_eq!(blue_label, "Ability: BLUE FIREBALL");
        assert_ne!(red_color, blue_color);
    }

    #[test]
    fn total_time_shows_hours_only_when_needed() {
        assert_eq!(super::format_total(0), "TOTAL 0:00");
        assert_eq!(super::format_total(3599), "TOTAL 59:59");
        assert_eq!(super::format_total(3600), "TOTAL 1:00:00");
        assert_eq!(super::format_total(3723), "TOTAL 1:02:03");
    }

    #[test]
    fn timer_text_rounds_up_to_whole_seconds() {
        assert_eq!(format_time(90.0), "COUNTDOWN 1:30");
        assert_eq!(format_time(61.2), "COUNTDOWN 1:02");
        assert_eq!(format_time(0.3), "COUNTDOWN 0:01");
        assert_eq!(format_time(0.0), "COUNTDOWN 0:00");
    }

    #[test]
    fn both_panels_fit_inside_the_fixed_16_by_9_viewport() {
        for width in [640.0, 1024.0, 1920.0] {
            let panel_width = (width * HUD_PANEL_WIDTH_PERCENT / 100.0).min(HUD_PANEL_MAX_WIDTH);
            let margin = width * HUD_PANEL_MARGIN_PERCENT / 100.0;
            assert!(2.0 * panel_width + 2.0 * margin <= width);
        }
    }

    #[test]
    fn hud_text_tracks_mapping_changes_on_the_next_update() {
        let mut assignments = LobbyAssignments::default();
        assignments.select_mode(LobbyMode::TwoKeyboards);
        let mut app = App::new();
        app.insert_resource(assignments)
            .insert_resource(InputMappings::default())
            .insert_resource(GameTuning::default())
            .add_systems(Update, update_player_huds);
        for player in PlayerId::ALL {
            app.world_mut().spawn((
                PlayerIdentity::for_player(player),
                AbilitySlots::starting_for(player.character()),
                AbilityResources::full(&GameTuning::default()),
            ));
        }
        let movement = app
            .world_mut()
            .spawn((
                HudLine {
                    player: PlayerId::One,
                    kind: HudLineKind::Movement,
                },
                Text::default(),
                TextColor(Color::WHITE),
            ))
            .id();
        let actions = app
            .world_mut()
            .spawn((
                HudLine {
                    player: PlayerId::One,
                    kind: HudLineKind::Actions,
                },
                Text::default(),
                TextColor(Color::WHITE),
            ))
            .id();

        app.update();

        assert_eq!(
            app.world().get::<Text>(movement).unwrap().0,
            "Move WASD: Up: W Left: A Down: S Right: D"
        );
        assert_eq!(app.world().get::<Text>(actions).unwrap().0, "Cast: F");

        app.world_mut()
            .resource_mut::<InputMappings>()
            .set_movement(PlayerId::One, MovementTransform::Rotate180);
        app.update();

        assert_eq!(
            app.world().get::<Text>(movement).unwrap().0,
            "Move WASD: Up: S Left: D Down: W Right: A"
        );
        assert_eq!(app.world().get::<Text>(actions).unwrap().0, "Cast: F");
    }
}
