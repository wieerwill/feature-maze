mod controls;

use bevy::{prelude::*, window::PrimaryWindow};

use super::{character_label, widgets::*};
use crate::{
    abilities::AbilityResources,
    level_timer::{LevelTimer, RunTimer},
    model::{AbilityKind, AbilitySlot, AbilitySlots, GameTuning, PlayerId, PlayerIdentity},
    player::{PLAYER_SPRITE_SHEET_PATH, PlayerBody},
    state::{GameState, GameplaySet},
};

const TIMER_WARNING_SECONDS: f32 = 10.;
const MARGIN: f32 = 16.;
const PLAYER_PANEL_SIZE: Vec2 = Vec2::new(296., 124.);
// Reserve room for an hours-long run even when the countdown is hidden.
const TIMER_MAX_SIZE: Vec2 = Vec2::new(240., 92.);
const MANA_BLUE: Color = Color::srgb_u8(92, 192, 242);

#[derive(Component)]
struct Hud;

#[derive(Component)]
enum Corner {
    Left,
    Right,
    Timer,
}

#[derive(Component)]
struct Countdown;

#[derive(Component)]
struct CountdownValue;

#[derive(Component)]
struct Total;

#[derive(Component)]
struct ManaFill(PlayerId);

#[derive(Component)]
struct ManaText(PlayerId);

#[derive(Component)]
struct AbilityText(PlayerId);

#[cfg(test)]
pub(crate) use controls::movement_labels;

pub struct HudPlugin;

impl Plugin for HudPlugin {
    /// Schedules HUD updates after presentation but outside the gameplay chain.
    /// This lets the HUD show a new level even when a pause skips its first gameplay tick.
    fn build(&self, app: &mut App) {
        app.init_resource::<LevelTimer>()
            .add_plugins(controls::plugin)
            .add_systems(Startup, spawn_hud)
            .add_systems(Update, (update_hud_visibility, scale_hud))
            .add_systems(
                Update,
                (
                    update_timer_display,
                    update_spell_labels,
                    update_mana_meters,
                    move_panels_clear_of_players,
                )
                    .after(GameplaySet::Presentation)
                    .run_if(in_state(GameState::Playing)),
            );
    }
}

/// Creates one hidden HUD that persists across level changes and restarts.
fn spawn_hud(mut commands: Commands, assets: Res<AssetServer>) {
    let sheet = assets.load(PLAYER_SPRITE_SHEET_PATH);
    commands.spawn((
        Name::new("Gameplay HUD"),
        backdrop_node(),
        ZIndex(100),
        Pickable::IGNORE,
        children![(
            Hud,
            Visibility::Hidden,
            Pickable::IGNORE,
            Node {
                width: px(DESIGN_SIZE.x),
                height: px(DESIGN_SIZE.y),
                flex_shrink: 0.,
                ..default()
            },
            children![
                player_panel(PlayerId::One, sheet.clone()),
                player_panel(PlayerId::Two, sheet),
                timer_panel()
            ]
        )],
    ));
}

/// Keeps the HUD visible beneath the pause menu and hides it outside play and pause.
fn update_hud_visibility(
    state: Res<State<GameState>>,
    mut hud: Single<&mut Visibility, With<Hud>>,
) {
    hud.set_if_neq(
        if matches!(state.get(), GameState::Playing | GameState::Paused) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        },
    );
}

/// Fits the design canvas to the window independently of the pause overlay.
fn scale_hud(
    window: Single<&Window, With<PrimaryWindow>>,
    mut hud: Single<&mut UiTransform, With<Hud>>,
) {
    let factor = menu_scale(&window);
    if factor > 0. && hud.scale.x != factor {
        hud.scale = Vec2::splat(factor);
    }
}

/// Projects both bodies into HUD coordinates, where positive Y points down,
/// then shifts any panel covering a player away from its corner.
fn move_panels_clear_of_players(
    camera: Single<&Transform, With<Camera2d>>,
    tuning: Res<GameTuning>,
    players: Query<(&Transform, &PlayerBody)>,
    mut panels: Query<(&Corner, &mut UiTransform)>,
) {
    let world_to_hud =
        DESIGN_SIZE.x / (tuning.viewport_tiles_x as f32 * tuning.tile_size_world_units);
    let player_bounds = players.iter().map(|(transform, body)| {
        let camera_offset = (transform.translation - camera.translation).truncate();
        let center = DESIGN_SIZE * 0.5 + camera_offset * Vec2::new(world_to_hud, -world_to_hud);
        Rect::from_center_half_size(center, body.half_extents * world_to_hud + Vec2::splat(6.))
    });
    for (corner, mut transform) in &mut panels {
        let offset = corner.unobstructed_offset(player_bounds.clone());
        transform.set_if_neq(UiTransform::from_xy(px(offset.x), px(offset.y)));
    }
}

impl Corner {
    /// Uses the timer's maximum size for overlap checks even when the countdown is hidden.
    fn resting_bounds(&self) -> Rect {
        let bottom_right = DESIGN_SIZE - Vec2::splat(MARGIN);
        let size = match self {
            Self::Left | Self::Right => PLAYER_PANEL_SIZE,
            Self::Timer => TIMER_MAX_SIZE,
        };
        let origin = match self {
            Self::Left => Vec2::new(MARGIN, bottom_right.y - size.y),
            Self::Right => bottom_right - size,
            Self::Timer => Vec2::new(bottom_right.x - size.x, MARGIN),
        };
        Rect::from_corners(origin, origin + size)
    }

    /// Picks the nearest free position along the edge. The gap exceeds a padded
    /// player's size, so two players can block at most two of the three positions.
    fn unobstructed_offset(&self, player_bounds: impl Iterator<Item = Rect> + Clone) -> Vec2 {
        const GAP: f32 = 64.;
        let resting_bounds = self.resting_bounds();
        let step = match self {
            Self::Left | Self::Right => Vec2::NEG_Y * (resting_bounds.height() + GAP),
            Self::Timer => Vec2::NEG_X * (resting_bounds.width() + GAP),
        };
        for offset in [Vec2::ZERO, step] {
            let bounds = resting_bounds.translate(offset);
            if player_bounds
                .clone()
                .all(|body| bounds.intersect(body).is_empty())
            {
                return offset;
            }
        }
        step * 2.
    }
}

/// Attaches the marker to the digits so the title stays fixed during updates.
fn timer_row(title: &str, value_marker: impl Component) -> impl Bundle {
    (
        Node {
            justify_content: JustifyContent::SpaceBetween,
            ..row(12.)
        },
        children![
            label(title, 15., GOLD),
            (value_marker, label("", 26., IVORY))
        ],
    )
}

/// Groups the optional level countdown with the run total in the top right.
fn timer_panel() -> impl Bundle {
    (
        Name::new("Timer HUD"),
        Corner::Timer,
        hud_panel(Node {
            right: px(MARGIN),
            top: px(MARGIN),
            min_width: px(212),
            align_items: AlignItems::Stretch,
            ..column(2.)
        }),
        children![
            (Countdown, timer_row("COUNTDOWN", CountdownValue)),
            timer_row("TOTAL", Total)
        ],
    )
}

/// Always shows the run total. Timed levels also show a countdown with a low-time warning.
fn update_timer_display(
    level_timer: Res<LevelTimer>,
    run_timer: Res<RunTimer>,
    mut countdown_row: Single<&mut Node, With<Countdown>>,
    mut countdown: Single<(&mut Text, &mut TextColor), With<CountdownValue>>,
    mut total: Single<&mut Text, (With<Total>, Without<CountdownValue>)>,
) {
    total.set_if_neq(Text::new(format_elapsed_time(run_timer.elapsed.as_secs())));
    let Some(remaining) = level_timer.remaining_seconds() else {
        if countdown_row.display != Display::None {
            countdown_row.display = Display::None;
        }
        return;
    };
    if countdown_row.display != Display::Flex {
        countdown_row.display = Display::Flex;
    }
    countdown
        .0
        .set_if_neq(Text::new(format_countdown(remaining)));
    countdown
        .1
        .set_if_neq(TextColor(if remaining <= TIMER_WARNING_SECONDS {
            Color::srgb(1.0, 0.35, 0.3)
        } else {
            IVORY
        }));
}

/// Includes the TOTAL label because the victory menu has no separate timer heading.
pub(super) fn format_total(seconds: u64) -> String {
    format!("TOTAL {}", format_elapsed_time(seconds))
}

/// Formats HUD and leaderboard times as `m:ss`, switching to `h:mm:ss` at one hour.
pub(super) fn format_elapsed_time(seconds: u64) -> String {
    if seconds >= 3600 {
        format!(
            "{}:{:02}:{:02}",
            seconds / 3600,
            seconds / 60 % 60,
            seconds % 60
        )
    } else {
        format!("{}:{:02}", seconds / 60, seconds % 60)
    }
}

/// Rounds up so the countdown shows `0:00` only when time has expired.
fn format_countdown(remaining_seconds: f32) -> String {
    let seconds = remaining_seconds.ceil() as u32;
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

/// Anchors each player's status and controls to the same corner across spell swaps.
fn player_panel(player: PlayerId, sheet: Handle<Image>) -> impl Bundle {
    let (corner, left, right, player_tag) = match player {
        PlayerId::One => (Corner::Left, px(MARGIN), Val::Auto, "P1"),
        PlayerId::Two => (Corner::Right, Val::Auto, px(MARGIN), "P2"),
    };
    (
        Name::new(format!("{} HUD", character_label(player.character()))),
        corner,
        hud_panel(Node {
            width: px(PLAYER_PANEL_SIZE.x),
            height: px(PLAYER_PANEL_SIZE.y),
            bottom: px(MARGIN),
            left,
            right,
            ..row(8.)
        }),
        children![
            (
                Node {
                    width: px(160),
                    align_items: AlignItems::Start,
                    ..column(6.)
                },
                children![
                    player_header(player, sheet, player_tag),
                    mana_meter(player),
                    controls::cast_key(player)
                ]
            ),
            controls::movement_cross(player)
        ],
    )
}

/// Pairs a fixed character portrait and name with a spell label that can change.
fn player_header(player: PlayerId, sheet: Handle<Image>, player_tag: &str) -> impl Bundle {
    (
        row(6.),
        children![
            portrait(player, sheet, 36.),
            (
                Node {
                    align_items: AlignItems::Start,
                    ..column(1.)
                },
                children![
                    (
                        row(8.),
                        children![
                            label(player_tag, 16., GOLD),
                            label(character_label(player.character()), 16., GOLD)
                        ]
                    ),
                    (AbilityText(player), label("", 15., IVORY))
                ]
            )
        ],
    )
}

/// Tags both the fill and percentage with the player who owns the mana pool.
fn mana_meter(player: PlayerId) -> impl Bundle {
    (
        Node {
            width: percent(100),
            justify_content: JustifyContent::SpaceBetween,
            ..row(0.)
        },
        children![
            label("MANA", 15., SAGE),
            (
                Node {
                    width: px(72),
                    height: px(10),
                    ..default()
                },
                BackgroundColor(Color::srgb_u8(5, 15, 23)),
                children![(
                    ManaFill(player),
                    Node {
                        height: percent(100),
                        ..default()
                    },
                    BackgroundColor(MANA_BLUE)
                )]
            ),
            (ManaText(player), label("", 16., IVORY))
        ],
    )
}

/// Reflects changes to the first ability slot, including swaps and empty slots.
fn update_spell_labels(
    players: Query<(&PlayerIdentity, &AbilitySlots), Changed<AbilitySlots>>,
    mut labels: Query<(&AbilityText, &mut Text, &mut TextColor)>,
) {
    for (identity, slots) in &players {
        let (name, tint) = match slots.get(AbilitySlot::One) {
            Some(AbilityKind::RedFireball) => ("RED FIREBALL", FIRE_RED),
            Some(AbilityKind::BlueFireball) => ("BLUE FIREBALL", FIRE_BLUE),
            None => ("EMPTY", IVORY),
        };
        for (marker, mut text, mut color) in &mut labels {
            if marker.0 == identity.player_id() {
                text.set_if_neq(Text::new(name));
                color.set_if_neq(TextColor(tint));
            }
        }
    }
}

/// Uses the same rounded percentage for the fill width and the numeric label.
fn update_mana_meters(
    players: Query<(&PlayerIdentity, &AbilityResources)>,
    mut values: Query<(&ManaText, &mut Text)>,
    mut bars: Query<(&ManaFill, &mut Node)>,
) {
    for (identity, resources) in &players {
        let player = identity.player_id();
        let mana_percent = resources.mana_percent.clamp(0., 100.).round();
        for (marker, mut bar) in &mut bars {
            if marker.0 == player && bar.width != percent(mana_percent) {
                bar.width = percent(mana_percent);
            }
        }
        for (marker, mut value) in &mut values {
            if marker.0 == player {
                value.set_if_neq(Text::new(format!("{mana_percent:.0}%")));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corner_panels_clear_both_players_and_leave_the_spawn_visible() {
        let body = |x, y| Rect::from_center_half_size(Vec2::new(x, y), Vec2::splat(26.));
        assert_eq!(
            Corner::Left.unobstructed_offset([body(200., 620.)].into_iter()),
            Vec2::new(0., -188.)
        );
        assert_eq!(
            Corner::Left.unobstructed_offset([body(340., 620.)].into_iter()),
            Vec2::ZERO
        );
        assert_eq!(
            Corner::Right.unobstructed_offset([body(1200., 620.), body(1200., 440.)].into_iter()),
            Vec2::new(0., -376.)
        );
        assert_eq!(
            Corner::Timer.unobstructed_offset([body(1150., 50.)].into_iter()),
            Vec2::new(-304., 0.)
        );
    }

    #[test]
    fn swapped_spell_keeps_mana_on_the_character() {
        let mut app = App::new();
        app.add_systems(Update, (update_mana_meters, update_spell_labels));
        let player = PlayerId::One;
        app.world_mut()
            .spawn(player_panel(player, Handle::default()));
        let witch = app
            .world_mut()
            .spawn((
                PlayerIdentity::for_player(player),
                AbilitySlots::starting_for(player.character()),
                AbilityResources::full(&GameTuning::default()),
            ))
            .id();
        app.update();
        let mut spell = app
            .world_mut()
            .query_filtered::<(&Text, &TextColor), With<AbilityText>>();
        let (text, red) = spell.single(app.world()).unwrap();
        assert_eq!(text.0, "RED FIREBALL");
        let red = *red;
        app.world_mut()
            .entity_mut(witch)
            .insert(AbilitySlots::single(AbilityKind::BlueFireball));
        app.world_mut()
            .get_mut::<AbilityResources>(witch)
            .unwrap()
            .mana_percent = 74.6;
        app.update();
        let (text, blue) = spell.single(app.world()).unwrap();
        assert_eq!(text.0, "BLUE FIREBALL");
        assert_ne!(red, *blue);
        let mut bar = app.world_mut().query_filtered::<&Node, With<ManaFill>>();
        assert_eq!(bar.single(app.world()).unwrap().width, percent(75));
        let mut value = app.world_mut().query_filtered::<&Text, With<ManaText>>();
        assert_eq!(value.single(app.world()).unwrap().0, "75%");
    }

    #[test]
    fn timer_hides_untimed_countdown_and_warns_in_final_ten_seconds() {
        let mut app = App::new();
        app.init_resource::<LevelTimer>()
            .init_resource::<RunTimer>()
            .add_systems(Update, update_timer_display);
        app.world_mut().spawn(timer_panel());
        let mut row = app.world_mut().query_filtered::<&Node, With<Countdown>>();
        let mut countdown_color = app
            .world_mut()
            .query_filtered::<&TextColor, With<CountdownValue>>();
        let mut total = app.world_mut().query_filtered::<&Text, With<Total>>();
        app.world_mut().resource_mut::<RunTimer>().elapsed = std::time::Duration::from_secs(3723);
        app.update();
        assert_eq!(total.single(app.world()).unwrap().0, "1:02:03");
        assert_eq!(row.single(app.world()).unwrap().display, Display::None);
        app.world_mut().resource_mut::<LevelTimer>().start(Some(10));
        app.update();
        assert_eq!(row.single(app.world()).unwrap().display, Display::Flex);
        assert_ne!(countdown_color.single(app.world()).unwrap().0, IVORY);
        app.world_mut().resource_mut::<LevelTimer>().start(Some(11));
        app.update();
        assert_eq!(countdown_color.single(app.world()).unwrap().0, IVORY);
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
        assert_eq!(format_countdown(90.0), "1:30");
        assert_eq!(format_countdown(61.2), "1:02");
        assert_eq!(format_countdown(0.3), "0:01");
        assert_eq!(format_countdown(0.0), "0:00");
    }
}
