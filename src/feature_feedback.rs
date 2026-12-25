use bevy::{prelude::*, time::Real};

use crate::{
    features::{FeatureApplied, FeatureTransactionSet},
    model::GameTuning,
    state::{GameState, GameplaySet},
};

const RING_Z: f32 = 3.0;

#[derive(Resource)]
struct FeatureRingAssets {
    mesh: Handle<Mesh>,
    material: Handle<ColorMaterial>,
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
struct FeatureRing {
    origin: Vec2,
    elapsed_seconds: f32,
    duration_seconds: f32,
}

#[derive(Component)]
struct FeatureFeedbackEntity;

pub struct FeatureFeedbackPlugin;

impl Plugin for FeatureFeedbackPlugin {
    /// Updates rings after camera movement so their radius reaches the current viewport corners.
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_feature_ring_assets)
            .add_systems(
                Update,
                update_feature_rings
                    .after(FeatureTransactionSet::Apply)
                    .after(GameplaySet::Presentation),
            )
            .add_systems(OnEnter(GameState::Lobby), clear_feature_feedback)
            .add_systems(OnEnter(GameState::Loading), clear_feature_feedback)
            .add_systems(OnEnter(GameState::Complete), clear_feature_feedback);
    }
}

fn setup_feature_ring_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.insert_resource(FeatureRingAssets {
        mesh: meshes.add(Annulus::new(0.995, 1.0).mesh().resolution(128).build()),
        material: materials.add(Color::srgb(1.0, 0.93, 0.65)),
    });
}

fn update_feature_rings(
    mut commands: Commands,
    mut applied: MessageReader<FeatureApplied>,
    assets: Res<FeatureRingAssets>,
    tuning: Res<GameTuning>,
    real_time: Res<Time<Real>>,
    cameras: Query<&Transform, With<Camera2d>>,
    mut rings: Query<(Entity, &mut FeatureRing, &mut Transform), Without<Camera2d>>,
) {
    let notifications: Vec<_> = applied.read().cloned().collect();
    let duration = tuning.slow_motion_real_seconds.max(0.0);
    if duration > 0.0 {
        for notification in notifications {
            commands.spawn((
                Name::new("Feature feedback ring"),
                FeatureFeedbackEntity,
                FeatureRing {
                    origin: notification.world_origin,
                    elapsed_seconds: 0.0,
                    duration_seconds: duration,
                },
                Mesh2d(assets.mesh.clone()),
                MeshMaterial2d(assets.material.clone()),
                Transform::from_translation(notification.world_origin.extend(RING_Z))
                    .with_scale(Vec3::splat(0.001)),
            ));
        }
    }

    let camera_center = cameras
        .iter()
        .next()
        .map(|camera| camera.translation.truncate());
    let viewport_size = Vec2::new(
        tuning.viewport_tiles_x as f32 * tuning.tile_size_world_units,
        tuning.viewport_tiles_y as f32 * tuning.tile_size_world_units,
    );
    for (entity, mut ring, mut transform) in &mut rings {
        ring.elapsed_seconds += real_time.delta_secs();
        if ring.elapsed_seconds >= ring.duration_seconds {
            commands.entity(entity).despawn();
            continue;
        }
        let Some(camera_center) = camera_center else {
            continue;
        };
        let radius = farthest_viewport_distance(ring.origin, camera_center, viewport_size);
        let progress = ring.elapsed_seconds / ring.duration_seconds;
        transform.scale = Vec3::splat((radius * progress).max(0.001));
    }
}

fn farthest_viewport_distance(origin: Vec2, camera_center: Vec2, viewport_size: Vec2) -> f32 {
    let half_size = viewport_size / 2.0;
    [
        camera_center + Vec2::new(-half_size.x, -half_size.y),
        camera_center + Vec2::new(-half_size.x, half_size.y),
        camera_center + Vec2::new(half_size.x, -half_size.y),
        camera_center + half_size,
    ]
    .into_iter()
    .map(|corner| origin.distance(corner))
    .fold(0.0, f32::max)
}

fn clear_feature_feedback(
    mut commands: Commands,
    entities: Query<Entity, With<FeatureFeedbackEntity>>,
) {
    for entity in &entities {
        commands.entity(entity).despawn();
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::{prelude::*, time::Real};

    use super::{
        FeatureFeedbackEntity, FeatureRing, FeatureRingAssets, farthest_viewport_distance,
        update_feature_rings,
    };
    use crate::{
        features::{FeatureApplied, FeatureTransactionSet},
        model::{GameTuning, LevelId, StableObjectId},
        world::level::FeatureId,
    };

    #[derive(Resource, Default)]
    struct TestFrameDelta(Duration);

    #[derive(Resource, Default)]
    struct NextFeatureApplied(Option<FeatureApplied>);

    fn advance_real_time(frame_delta: Res<TestFrameDelta>, mut time: ResMut<Time<Real>>) {
        time.advance_by(frame_delta.0);
    }

    fn publish_feature_applied(
        mut next: ResMut<NextFeatureApplied>,
        mut applied: MessageWriter<FeatureApplied>,
    ) {
        if let Some(notification) = next.0.take() {
            applied.write(notification);
        }
    }

    fn test_app() -> (App, Entity) {
        let mut app = App::new();
        app.insert_resource(GameTuning::default())
            .insert_resource(Time::<Real>::default())
            .insert_resource(FeatureRingAssets {
                mesh: Handle::default(),
                material: Handle::default(),
            })
            .init_resource::<TestFrameDelta>()
            .init_resource::<NextFeatureApplied>()
            .add_message::<FeatureApplied>()
            .add_systems(
                Update,
                (
                    advance_real_time,
                    publish_feature_applied.in_set(FeatureTransactionSet::Apply),
                    update_feature_rings.after(FeatureTransactionSet::Apply),
                )
                    .chain(),
            );
        let camera = app.world_mut().spawn((Camera2d, Transform::default())).id();
        (app, camera)
    }

    fn update(app: &mut App, delta: Duration, notification: Option<FeatureApplied>) {
        app.world_mut().resource_mut::<TestFrameDelta>().0 = delta;
        app.world_mut().resource_mut::<NextFeatureApplied>().0 = notification;
        app.update();
    }

    fn applied_at(origin: Vec2) -> FeatureApplied {
        FeatureApplied {
            trigger_id: StableObjectId::new(LevelId::new(7), 12),
            feature_id: FeatureId::new("invert_controls"),
            world_origin: origin,
        }
    }

    #[test]
    fn off_center_ring_reaches_the_farthest_viewport_edge_as_camera_moves() {
        let (mut app, camera) = test_app();
        let origin = Vec2::new(400.0, 200.0);
        update(&mut app, Duration::ZERO, Some(applied_at(origin)));
        update(&mut app, Duration::from_millis(300), None);

        let ring = app
            .world_mut()
            .query::<(&FeatureRing, &Transform)>()
            .single(app.world())
            .expect("one ring should be active");
        let viewport = Vec2::new(1024.0, 576.0);
        let expected = farthest_viewport_distance(origin, Vec2::ZERO, viewport) * 0.5;
        assert_eq!(ring.0.origin, origin);
        assert!((ring.1.scale.x - expected).abs() < 0.01);

        app.world_mut()
            .get_mut::<Transform>(camera)
            .unwrap()
            .translation
            .y = 96.0;
        update(&mut app, Duration::from_millis(100), None);
        let ring = app
            .world_mut()
            .query::<(&FeatureRing, &Transform)>()
            .single(app.world())
            .expect("ring remains active while expanding");
        let expected =
            farthest_viewport_distance(origin, Vec2::new(0.0, 96.0), viewport) * (2.0 / 3.0);
        assert!((ring.1.scale.x - expected).abs() < 0.01);
    }

    #[test]
    fn feedback_entities_are_removed_after_the_bounded_lifetime() {
        let (mut app, _) = test_app();
        update(
            &mut app,
            Duration::ZERO,
            Some(applied_at(Vec2::new(-300.0, 240.0))),
        );
        update(&mut app, Duration::from_millis(601), None);

        assert_eq!(
            app.world_mut()
                .query_filtered::<Entity, With<FeatureFeedbackEntity>>()
                .iter(app.world())
                .count(),
            0
        );
    }

    #[test]
    fn farthest_viewport_distance_covers_every_corner() {
        let origin = Vec2::new(-500.0, 220.0);
        let camera_center = Vec2::new(0.0, 80.0);
        let viewport = Vec2::new(1024.0, 576.0);
        let radius = farthest_viewport_distance(origin, camera_center, viewport);

        for corner in [
            camera_center + Vec2::new(-512.0, -288.0),
            camera_center + Vec2::new(-512.0, 288.0),
            camera_center + Vec2::new(512.0, -288.0),
            camera_center + Vec2::new(512.0, 288.0),
        ] {
            assert!(radius >= origin.distance(corner));
        }
    }
}
