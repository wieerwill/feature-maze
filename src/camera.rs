use bevy::{
    camera::{ScalingMode, Viewport},
    prelude::*,
    window::{MonitorSelection, PrimaryWindow, WindowMode},
};

use crate::{
    model::{GameTuning, PlayerId, PlayerIdentity},
    player::PlayerBody,
    state::GameplaySet,
    world::level::{CollisionGeometry, WorldRect},
};

const VIEW_WIDTH: f32 = 1024.0;
const VIEW_HEIGHT: f32 = 576.0;

#[derive(Component)]
struct GameCamera;

pub struct ViewportPlugin;

impl Plugin for ViewportPlugin {
    /// Fits the viewport in every state and follows the players after movement resolves.
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_game_camera)
            .add_systems(Update, fit_camera_viewport)
            .add_systems(OnEnter(crate::state::GameState::Lobby), reset_camera)
            .add_systems(OnEnter(crate::state::GameState::Loading), reset_camera)
            .add_systems(Update, follow_camera.in_set(GameplaySet::Presentation));
    }
}

fn reset_camera(mut cameras: Query<&mut Transform, With<GameCamera>>) {
    for mut transform in &mut cameras {
        transform.translation = Vec3::ZERO;
    }
}

pub(crate) fn initial_window_mode() -> WindowMode {
    WindowMode::BorderlessFullscreen(MonitorSelection::Current)
}

fn spawn_game_camera(mut commands: Commands) {
    commands.spawn((
        Name::new("Game camera"),
        GameCamera,
        Camera2d,
        fixed_projection(),
    ));
}

fn fixed_projection() -> Projection {
    Projection::Orthographic(OrthographicProjection {
        scaling_mode: ScalingMode::Fixed {
            width: VIEW_WIDTH,
            height: VIEW_HEIGHT,
        },
        ..OrthographicProjection::default_2d()
    })
}

fn fit_camera_viewport(
    windows: Query<&Window, With<PrimaryWindow>>,
    mut cameras: Query<&mut Camera, With<GameCamera>>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    let size = UVec2::new(window.physical_width(), window.physical_height());
    let Some(viewport) = letterboxed_viewport(size) else {
        return;
    };
    for mut camera in &mut cameras {
        camera.viewport = Some(viewport.clone());
    }
}

fn follow_camera(
    tuning: Res<GameTuning>,
    geometry: Res<CollisionGeometry>,
    players: Query<(&PlayerIdentity, &PlayerBody, &Transform), Without<GameCamera>>,
    mut cameras: Query<&mut Transform, With<GameCamera>>,
) {
    let Some(bounds) = geometry.bounds else {
        return;
    };
    let mut players: Vec<_> = players
        .iter()
        .map(|(identity, body, transform)| {
            (
                identity.player_id(),
                transform.translation.y,
                body.half_extents.y,
            )
        })
        .collect();
    players.sort_by_key(|player| match player.0 {
        PlayerId::One => 0,
        PlayerId::Two => 1,
    });
    let [
        (_, first_y, first_half_height),
        (_, second_y, second_half_height),
    ] = players.as_slice()
    else {
        return;
    };

    let tile_size = tuning.tile_size_world_units;
    let viewport_height = tuning.viewport_tiles_y as f32 * tile_size;
    let margin = tuning.camera_margin_tiles * tile_size;
    match camera_center_y(
        [
            (*first_y, *first_half_height),
            (*second_y, *second_half_height),
        ],
        bounds,
        viewport_height,
        margin,
    ) {
        Ok(center_y) => {
            for mut transform in &mut cameras {
                transform.translation.y = center_y;
            }
        }
        Err(error) => error_once!("Camera framing constraints are invalid: {error:?}"),
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum CameraConstraintError {
    InvalidInput,
    PlayersCannotFit,
}

pub(crate) fn camera_center_y(
    players: [(f32, f32); 2],
    bounds: WorldRect,
    viewport_height: f32,
    margin: f32,
) -> Result<f32, CameraConstraintError> {
    if !viewport_height.is_finite()
        || viewport_height <= 0.0
        || !margin.is_finite()
        || margin < 0.0
        || !bounds.min.y.is_finite()
        || !bounds.max.y.is_finite()
        || bounds.min.y >= bounds.max.y
        || players.iter().any(|(y, half_height)| {
            !y.is_finite() || !half_height.is_finite() || *half_height < 0.0
        })
    {
        return Err(CameraConstraintError::InvalidInput);
    }

    let midpoint = (players[0].0 + players[1].0) / 2.0;
    let target = midpoint + viewport_height * 0.1;
    let level_height = bounds.max.y - bounds.min.y;
    let level_center = (bounds.min.y + bounds.max.y) / 2.0;
    if level_height <= viewport_height {
        if interval_contains(players, viewport_height, 0.0, level_center) {
            return Ok(level_center);
        }
        return Err(CameraConstraintError::PlayersCannotFit);
    }

    let camera_min = bounds.min.y + viewport_height / 2.0;
    let camera_max = bounds.max.y - viewport_height / 2.0;
    if player_visibility_interval(players, viewport_height, margin).is_none() {
        return Err(CameraConstraintError::PlayersCannotFit);
    }
    for requested_margin in [margin, 0.0] {
        if let Some((minimum, maximum)) = intersect_player_intervals(
            players,
            viewport_height,
            requested_margin,
            camera_min,
            camera_max,
        ) {
            return Ok(target.clamp(minimum, maximum));
        }
    }
    Err(CameraConstraintError::PlayersCannotFit)
}

fn interval_contains(
    players: [(f32, f32); 2],
    viewport_height: f32,
    margin: f32,
    center: f32,
) -> bool {
    players.iter().all(|(y, half_height)| {
        center >= y + half_height + margin - viewport_height / 2.0
            && center <= y - half_height - margin + viewport_height / 2.0
    })
}

fn intersect_player_intervals(
    players: [(f32, f32); 2],
    viewport_height: f32,
    margin: f32,
    camera_min: f32,
    camera_max: f32,
) -> Option<(f32, f32)> {
    let (player_minimum, player_maximum) =
        player_visibility_interval(players, viewport_height, margin)?;
    let minimum = camera_min.max(player_minimum);
    let maximum = camera_max.min(player_maximum);
    (minimum <= maximum).then_some((minimum, maximum))
}

fn player_visibility_interval(
    players: [(f32, f32); 2],
    viewport_height: f32,
    margin: f32,
) -> Option<(f32, f32)> {
    let mut minimum = f32::NEG_INFINITY;
    let mut maximum = f32::INFINITY;
    for (y, half_height) in players {
        minimum = minimum.max(y + half_height + margin - viewport_height / 2.0);
        maximum = maximum.min(y - half_height - margin + viewport_height / 2.0);
    }
    (minimum <= maximum).then_some((minimum, maximum))
}

fn letterboxed_viewport(window_size: UVec2) -> Option<Viewport> {
    let width = window_size.x as u64;
    let height = window_size.y as u64;
    if width == 0 || height == 0 {
        return None;
    }

    let size = if width * 9 > height * 16 {
        UVec2::new((height * 16 / 9) as u32, window_size.y)
    } else {
        UVec2::new(window_size.x, (width * 9 / 16) as u32)
    };
    if size.x == 0 || size.y == 0 {
        return None;
    }
    Some(Viewport {
        physical_position: (window_size - size) / 2,
        physical_size: size,
        ..default()
    })
}

#[cfg(test)]
mod tests {
    use bevy::prelude::*;
    use bevy::window::{PrimaryWindow, WindowResolution};

    use super::{
        CameraConstraintError, GameCamera, ScalingMode, VIEW_HEIGHT, VIEW_WIDTH, WindowMode,
        camera_center_y, fit_camera_viewport, fixed_projection, follow_camera, initial_window_mode,
        letterboxed_viewport, reset_camera, spawn_game_camera,
    };
    use crate::{
        model::{GameTuning, PlayerId, PlayerIdentity},
        player::PlayerBody,
        world::level::{CollisionGeometry, LevelDefinition, LevelObject, WorldRect},
    };

    fn level_bounds(min_y: f32, max_y: f32) -> WorldRect {
        WorldRect {
            min: Vec2::new(-100.0, min_y),
            max: Vec2::new(100.0, max_y),
        }
    }

    #[test]
    fn loading_reset_returns_camera_to_origin() {
        let mut app = App::new();
        let camera = app
            .world_mut()
            .spawn((GameCamera, Transform::from_xyz(24.0, 480.0, 0.0)))
            .id();
        app.add_systems(Update, reset_camera);

        app.update();

        assert_eq!(
            app.world().get::<Transform>(camera).unwrap().translation,
            Vec3::ZERO
        );
    }

    #[test]
    fn camera_targets_player_midpoint_with_north_bias() {
        let equal = camera_center_y(
            [(0.0, 10.0), (0.0, 10.0)],
            level_bounds(-500.0, 500.0),
            100.0,
            10.0,
        )
        .unwrap();
        assert_eq!(equal, 10.0);

        let separated = camera_center_y(
            [(-20.0, 10.0), (30.0, 10.0)],
            level_bounds(-500.0, 500.0),
            100.0,
            10.0,
        )
        .unwrap();
        assert_eq!(separated, 10.0);
    }

    #[test]
    fn camera_relaxes_margin_at_level_edges_and_centers_short_levels() {
        let edge = camera_center_y(
            [(-190.0, 10.0), (-180.0, 10.0)],
            level_bounds(-200.0, 200.0),
            100.0,
            10.0,
        )
        .unwrap();
        assert_eq!(edge, -150.0);

        let short = camera_center_y(
            [(-10.0, 5.0), (10.0, 5.0)],
            level_bounds(-20.0, 20.0),
            100.0,
            10.0,
        )
        .unwrap();
        assert_eq!(short, 0.0);
    }

    #[test]
    fn camera_rejects_impossible_player_intervals_and_invalid_input() {
        assert_eq!(
            camera_center_y(
                [(-60.0, 5.0), (60.0, 5.0)],
                level_bounds(-500.0, 500.0),
                100.0,
                0.0,
            ),
            Err(CameraConstraintError::PlayersCannotFit)
        );
        assert_eq!(
            camera_center_y(
                [(0.0, 5.0), (0.0, 5.0)],
                level_bounds(-500.0, 500.0),
                0.0,
                0.0,
            ),
            Err(CameraConstraintError::InvalidInput)
        );

        assert_eq!(
            camera_center_y(
                [(-36.0, 5.0), (36.0, 5.0)],
                level_bounds(-500.0, 500.0),
                100.0,
                10.0,
            ),
            Err(CameraConstraintError::PlayersCannotFit)
        );
    }

    #[test]
    fn viewport_fills_sixteen_by_nine_windows_and_centers_letterbox() {
        let standard = letterboxed_viewport(UVec2::new(1920, 1080)).unwrap();
        assert_eq!(standard.physical_position, UVec2::ZERO);
        assert_eq!(standard.physical_size, UVec2::new(1920, 1080));

        let four_by_three = letterboxed_viewport(UVec2::new(1440, 1080)).unwrap();
        assert_eq!(four_by_three.physical_position, UVec2::new(0, 135));
        assert_eq!(four_by_three.physical_size, UVec2::new(1440, 810));

        let ultrawide = letterboxed_viewport(UVec2::new(2560, 1080)).unwrap();
        assert_eq!(ultrawide.physical_position, UVec2::new(320, 0));
        assert_eq!(ultrawide.physical_size, UVec2::new(1920, 1080));
    }

    #[test]
    fn viewport_skips_empty_windows_and_projection_keeps_fixed_logical_size() {
        assert!(letterboxed_viewport(UVec2::ZERO).is_none());
        let Projection::Orthographic(projection) = fixed_projection() else {
            unreachable!();
        };
        assert!(matches!(
            projection.scaling_mode,
            ScalingMode::Fixed { width, height }
                if width == VIEW_WIDTH && height == VIEW_HEIGHT
        ));
        assert_eq!(projection.scale, 1.0);
        assert_eq!(
            initial_window_mode(),
            WindowMode::BorderlessFullscreen(MonitorSelection::Current)
        );
    }

    #[test]
    fn game_camera_starts_centered_with_fixed_logical_view() {
        let mut app = App::new();
        app.add_systems(Startup, spawn_game_camera);
        app.update();

        let world = app.world_mut();
        let mut query =
            world.query_filtered::<(&Camera, &Projection, &Transform), With<GameCamera>>();
        let (camera, projection, transform) = query.single(world).unwrap();
        assert!(camera.viewport.is_none());
        assert_eq!(transform.translation, Vec3::ZERO);
        let Projection::Orthographic(projection) = projection else {
            unreachable!();
        };
        assert_eq!(projection.scale, 1.0);
        assert!(matches!(
            projection.scaling_mode,
            ScalingMode::Fixed { width, height }
                if width == VIEW_WIDTH && height == VIEW_HEIGHT
        ));
    }

    #[test]
    fn camera_follow_system_runs_with_players_and_camera_in_the_same_world() {
        let mut app = App::new();
        app.insert_resource(GameTuning::default())
            .insert_resource(CollisionGeometry {
                bounds: Some(level_bounds(-1000.0, 1000.0)),
                ..default()
            })
            .add_systems(Update, follow_camera);
        let camera = app
            .world_mut()
            .spawn((GameCamera, Transform::from_xyz(24.0, 0.0, 0.0)))
            .id();
        for player in PlayerId::ALL {
            app.world_mut().spawn((
                PlayerIdentity::for_player(player),
                PlayerBody {
                    half_extents: Vec2::splat(16.0),
                },
                Transform::default(),
            ));
        }

        app.update();

        let transform = app.world().get::<Transform>(camera).unwrap();
        assert_eq!(transform.translation.x, 24.0);
        assert!((transform.translation.y - 57.6).abs() < 0.001);
    }

    #[test]
    fn camera_tracks_northward_movement_in_level_001() {
        let level = LevelDefinition::load_validated(
            "assets/levels/level-001.tmx",
            &["invert_controls", "swap_abilities"],
            &["intro_default"],
        )
        .expect("production level should validate");
        let positions = PlayerId::ALL.map(|player_id| {
            let character = player_id.character();
            level
                .objects
                .iter()
                .find_map(|object| match object {
                    LevelObject::Spawn {
                        character: spawn_character,
                        position,
                        ..
                    } if *spawn_character == character => Some(*position),
                    _ => None,
                })
                .expect("production level has a spawn for each player")
        });
        let mut app = App::new();
        app.insert_resource(GameTuning::default())
            .insert_resource(level.collision_geometry())
            .add_systems(Update, follow_camera);
        let camera = app
            .world_mut()
            .spawn((GameCamera, Transform::default()))
            .id();
        let players: Vec<_> = PlayerId::ALL
            .into_iter()
            .zip(positions)
            .map(|(player_id, position)| {
                app.world_mut()
                    .spawn((
                        PlayerIdentity::for_player(player_id),
                        PlayerBody {
                            half_extents: Vec2::splat(16.0),
                        },
                        Transform::from_translation(position.extend(2.0)),
                    ))
                    .id()
            })
            .collect();

        app.update();
        let south_camera_y = app.world().get::<Transform>(camera).unwrap().translation.y;
        for player in players {
            app.world_mut()
                .get_mut::<Transform>(player)
                .unwrap()
                .translation
                .y += 512.0;
        }
        app.update();
        let north_camera_y = app.world().get::<Transform>(camera).unwrap().translation.y;

        assert!(north_camera_y > south_camera_y + 100.0);
    }

    #[test]
    fn camera_viewport_tracks_primary_window_resize() {
        let mut app = App::new();
        app.add_systems(Startup, spawn_game_camera)
            .add_systems(Update, fit_camera_viewport);
        let window = app
            .world_mut()
            .spawn((
                PrimaryWindow,
                Window {
                    resolution: WindowResolution::new(1920, 1080),
                    ..default()
                },
            ))
            .id();
        app.update();

        let camera_entity = app
            .world_mut()
            .query_filtered::<Entity, With<GameCamera>>()
            .single(app.world())
            .unwrap();
        let initial_transform = *app.world().get::<Transform>(camera_entity).unwrap();
        let expected = letterboxed_viewport(UVec2::new(1920, 1080)).unwrap();
        let actual = app
            .world()
            .get::<Camera>(camera_entity)
            .unwrap()
            .viewport
            .as_ref()
            .unwrap();
        assert_eq!(actual.physical_position, expected.physical_position);
        assert_eq!(actual.physical_size, expected.physical_size);
        assert_eq!(
            *app.world().get::<Transform>(camera_entity).unwrap(),
            initial_transform
        );
        assert_fixed_projection(app.world().get::<Projection>(camera_entity).unwrap());

        app.world_mut()
            .get_mut::<Window>(window)
            .unwrap()
            .resolution
            .set_physical_resolution(1440, 1080);
        app.update();
        let expected = letterboxed_viewport(UVec2::new(1440, 1080)).unwrap();
        let actual = app
            .world()
            .get::<Camera>(camera_entity)
            .unwrap()
            .viewport
            .as_ref()
            .unwrap();
        assert_eq!(actual.physical_position, expected.physical_position);
        assert_eq!(actual.physical_size, expected.physical_size);
        assert_eq!(
            *app.world().get::<Transform>(camera_entity).unwrap(),
            initial_transform
        );
        assert_fixed_projection(app.world().get::<Projection>(camera_entity).unwrap());
    }

    fn assert_fixed_projection(projection: &Projection) {
        let Projection::Orthographic(projection) = projection else {
            unreachable!();
        };
        assert_eq!(projection.scale, 1.0);
        assert!(matches!(
            projection.scaling_mode,
            ScalingMode::Fixed { width, height }
                if width == VIEW_WIDTH && height == VIEW_HEIGHT
        ));
    }
}
