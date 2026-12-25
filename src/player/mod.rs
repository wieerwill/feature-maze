use bevy::prelude::*;

use crate::{
    camera::camera_center_y,
    input::MappedMovementIntent,
    model::{CharacterKind, GameTuning, PlayerIdentity},
    state::GameplaySet,
    world::level::CollisionGeometry,
};

pub(crate) const PLAYER_SPRITE_SHEET_PATH: &str = "player-characters.png";
pub(crate) const PLAYER_SPRITE_COLUMNS: u32 = 4;
const PLAYER_WALK_FRAME_SECONDS: f32 = 0.12;

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct PlayerBody {
    pub half_extents: Vec2,
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct PlayerFacing(pub Vec2);

impl Default for PlayerFacing {
    fn default() -> Self {
        Self(Vec2::Y)
    }
}

#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct PlayerMovementSegment {
    pub start: Vec2,
    pub end: Vec2,
}

#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct PlayerSpriteAnimation {
    frame_index: usize,
    frame_elapsed_seconds: f32,
}

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    /// Runs animation after collision resolution so a fully blocked player stays idle.
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            move_players.in_set(GameplaySet::MovementAndCollision),
        )
        .add_systems(
            Update,
            animate_player_sprites.in_set(GameplaySet::Presentation),
        );
    }
}

#[derive(Clone, Copy)]
struct PlayerMotion {
    entity: Entity,
    player_id: crate::model::PlayerId,
    proposal: PlayerProposal,
    intent: Vec2,
}

#[derive(Clone, Copy)]
struct PlayerProposal {
    character: CharacterKind,
    start: Vec2,
    delta: Vec2,
    half_extents: Vec2,
}

fn move_players(
    time: Res<Time<Virtual>>,
    tuning: Res<GameTuning>,
    intents: Res<MappedMovementIntent>,
    geometry: Res<CollisionGeometry>,
    mut players: Query<(
        Entity,
        &PlayerIdentity,
        &PlayerBody,
        &mut Transform,
        &mut PlayerFacing,
    )>,
    mut movement_segments: Query<&mut PlayerMovementSegment>,
) {
    let speed = tuning.movement_speed_tiles_per_second * tuning.tile_size_world_units;
    let delta_seconds = time.delta_secs();
    let mut motions: Vec<_> = players
        .iter_mut()
        .map(|(entity, identity, body, transform, _)| {
            let intent = intents.get(identity.player_id());
            PlayerMotion {
                entity,
                player_id: identity.player_id(),
                proposal: PlayerProposal {
                    character: identity.character(),
                    start: transform.translation.truncate(),
                    delta: intent * speed * delta_seconds,
                    half_extents: body.half_extents,
                },
                intent,
            }
        })
        .collect();
    motions.sort_by_key(|motion| match motion.player_id {
        crate::model::PlayerId::One => 0,
        crate::model::PlayerId::Two => 1,
    });

    let positions = if let [first, second] = motions.as_slice() {
        resolve_pair_movement_with_camera(
            [first.proposal, second.proposal],
            &geometry,
            tuning.viewport_tiles_y as f32 * tuning.tile_size_world_units,
            tuning.camera_margin_tiles * tuning.tile_size_world_units,
        )
        .to_vec()
    } else {
        motions
            .iter()
            .map(|motion| {
                resolve_player_movement(
                    motion.proposal.start,
                    motion.proposal.delta,
                    motion.proposal.character,
                    motion.proposal.half_extents,
                    &geometry,
                )
            })
            .collect()
    };

    for (motion, position) in motions.into_iter().zip(positions) {
        let Ok((_, _, _, mut transform, mut facing)) = players.get_mut(motion.entity) else {
            continue;
        };
        transform.translation.x = position.x;
        transform.translation.y = position.y;
        if let Ok(mut segment) = movement_segments.get_mut(motion.entity) {
            segment.start = motion.proposal.start;
            segment.end = position;
        }
        if motion.intent != Vec2::ZERO {
            facing.0 = motion.intent.normalize();
        }
    }
}

fn animate_player_sprites(
    time: Res<Time<Virtual>>,
    mut players: Query<(
        &PlayerIdentity,
        &PlayerFacing,
        &PlayerMovementSegment,
        &mut PlayerSpriteAnimation,
        &mut Sprite,
        &mut Transform,
    )>,
) {
    for (identity, facing, movement, mut animation, mut sprite, mut transform) in &mut players {
        let is_moving = movement.start.distance_squared(movement.end) > f32::EPSILON;
        advance_player_sprite_animation(&mut animation, is_moving, time.delta_secs());
        if facing.0 != Vec2::ZERO {
            transform.rotation =
                Quat::from_rotation_z(sprite_rotation(identity.character(), facing.0));
        }
        let Some(atlas) = sprite.texture_atlas.as_mut() else {
            continue;
        };
        atlas.index = player_sprite_index(identity.character(), animation.frame_index);
    }
}

fn advance_player_sprite_animation(
    animation: &mut PlayerSpriteAnimation,
    is_moving: bool,
    delta_seconds: f32,
) {
    if !is_moving {
        animation.frame_index = 0;
        animation.frame_elapsed_seconds = 0.0;
        return;
    }

    if animation.frame_index == 0 {
        animation.frame_index = 1;
    }
    animation.frame_elapsed_seconds += delta_seconds;
    if animation.frame_elapsed_seconds >= PLAYER_WALK_FRAME_SECONDS {
        let steps = (animation.frame_elapsed_seconds / PLAYER_WALK_FRAME_SECONDS).floor() as usize;
        animation.frame_elapsed_seconds %= PLAYER_WALK_FRAME_SECONDS;
        animation.frame_index = 1 + (animation.frame_index - 1 + steps) % 3;
    }
}

fn player_sprite_index(character: CharacterKind, frame_index: usize) -> usize {
    let row = match character {
        CharacterKind::Witch => 0,
        CharacterKind::Druid => 1,
    };
    row * PLAYER_SPRITE_COLUMNS as usize + frame_index.min(PLAYER_SPRITE_COLUMNS as usize - 1)
}

fn sprite_rotation(character: CharacterKind, facing: Vec2) -> f32 {
    let rotation = facing.y.atan2(facing.x) - std::f32::consts::FRAC_PI_2;
    rotation
        + match character {
            CharacterKind::Witch => std::f32::consts::PI,
            CharacterKind::Druid => 0.0,
        }
}

fn resolve_pair_movement_with_camera(
    proposals: [PlayerProposal; 2],
    geometry: &CollisionGeometry,
    viewport_height: f32,
    margin: f32,
) -> [Vec2; 2] {
    let max_step = proposals
        .iter()
        .map(|proposal| proposal.half_extents.min_element())
        .fold(f32::INFINITY, f32::min)
        .max(1.0);
    let steps = (proposals[0].delta.length().max(proposals[1].delta.length()) / max_step)
        .ceil()
        .max(1.0) as u32;
    let deltas = [
        proposals[0].delta / steps as f32,
        proposals[1].delta / steps as f32,
    ];
    let mut positions = [proposals[0].start, proposals[1].start];

    for _ in 0..steps {
        let proposed = resolve_pair_step(positions, deltas, proposals, geometry);
        if camera_can_frame(proposed, proposals, geometry, viewport_height, margin) {
            positions = proposed;
            continue;
        }

        let mut low = 0.0;
        let mut high = 1.0;
        for _ in 0..20 {
            let fraction = (low + high) / 2.0;
            let constrained_deltas = [
                scale_outward_motion(0, positions, deltas, fraction),
                scale_outward_motion(1, positions, deltas, fraction),
            ];
            let constrained = resolve_pair_step(positions, constrained_deltas, proposals, geometry);
            if camera_can_frame(constrained, proposals, geometry, viewport_height, margin) {
                low = fraction;
            } else {
                high = fraction;
            }
        }
        let constrained_deltas = [
            scale_outward_motion(0, positions, deltas, low),
            scale_outward_motion(1, positions, deltas, low),
        ];
        positions = resolve_pair_step(positions, constrained_deltas, proposals, geometry);
    }
    positions
}

fn resolve_pair_step(
    starts: [Vec2; 2],
    deltas: [Vec2; 2],
    proposals: [PlayerProposal; 2],
    geometry: &CollisionGeometry,
) -> [Vec2; 2] {
    let resolve = |index: usize, fraction: f32| {
        resolve_player_movement(
            starts[index],
            deltas[index] * fraction,
            proposals[index].character,
            proposals[index].half_extents,
            geometry,
        )
    };
    let proposed = [resolve(0, 1.0), resolve(1, 1.0)];
    if !players_overlap(proposed, proposals) {
        return proposed;
    }

    let mut low = 0.0;
    let mut high = 1.0;
    for _ in 0..20 {
        let fraction = (low + high) / 2.0;
        if players_overlap([resolve(0, fraction), resolve(1, fraction)], proposals) {
            high = fraction;
        } else {
            low = fraction;
        }
    }
    [resolve(0, low), resolve(1, low)]
}

fn scale_outward_motion(
    index: usize,
    positions: [Vec2; 2],
    deltas: [Vec2; 2],
    fraction: f32,
) -> Vec2 {
    let other = 1 - index;
    if (positions[index].y - positions[other].y) * deltas[index].y > 0.0 {
        Vec2::new(deltas[index].x, deltas[index].y * fraction)
    } else {
        deltas[index]
    }
}

fn camera_can_frame(
    positions: [Vec2; 2],
    proposals: [PlayerProposal; 2],
    geometry: &CollisionGeometry,
    viewport_height: f32,
    margin: f32,
) -> bool {
    if viewport_height <= 0.0 || geometry.bounds.is_none() {
        return true;
    }
    geometry.bounds.is_none_or(|bounds| {
        camera_center_y(
            [
                (positions[0].y, proposals[0].half_extents.y),
                (positions[1].y, proposals[1].half_extents.y),
            ],
            bounds,
            viewport_height,
            margin,
        )
        .is_ok()
    })
}

fn players_overlap(positions: [Vec2; 2], proposals: [PlayerProposal; 2]) -> bool {
    let overlap = proposals[0].half_extents + proposals[1].half_extents;
    (positions[0].x - positions[1].x).abs() < overlap.x
        && (positions[0].y - positions[1].y).abs() < overlap.y
}

fn resolve_player_movement(
    start: Vec2,
    delta: Vec2,
    character: CharacterKind,
    half_extents: Vec2,
    geometry: &CollisionGeometry,
) -> Vec2 {
    let mut position = start;
    let max_step = half_extents.min_element().max(1.0);
    let steps = (delta.length() / max_step).ceil().max(1.0) as u32;
    let step = delta / steps as f32;
    for _ in 0..steps {
        move_axis(
            &mut position,
            step.x,
            character,
            half_extents,
            geometry,
            true,
        );
        move_axis(
            &mut position,
            step.y,
            character,
            half_extents,
            geometry,
            false,
        );
    }
    position
}

fn move_axis(
    position: &mut Vec2,
    delta: f32,
    character: CharacterKind,
    half_extents: Vec2,
    geometry: &CollisionGeometry,
    horizontal: bool,
) {
    let (axis, cross_axis, half_axis, half_cross) = if horizontal {
        (0, 1, half_extents.x, half_extents.y)
    } else {
        (1, 0, half_extents.y, half_extents.x)
    };
    let coordinate = |vector: Vec2, index: usize| if index == 0 { vector.x } else { vector.y };
    let current = coordinate(*position, axis);
    let cross = coordinate(*position, cross_axis);
    let mut target = current + delta;

    if let Some(bounds) = geometry.bounds {
        target = target.clamp(
            coordinate(bounds.min, axis) + half_axis,
            coordinate(bounds.max, axis) - half_axis,
        );
    }

    for solid in geometry
        .solids
        .iter()
        .chain(geometry.barriers.iter().map(|barrier| &barrier.bounds))
        .chain(geometry.doors.iter().map(|door| &door.bounds))
        .chain(
            geometry
                .traversals
                .iter()
                .filter(|traversal| traversal.allowed_character != character)
                .map(|traversal| &traversal.bounds),
        )
    {
        let solid_cross_min = coordinate(solid.min, cross_axis);
        let solid_cross_max = coordinate(solid.max, cross_axis);
        if cross + half_cross <= solid_cross_min || cross - half_cross >= solid_cross_max {
            continue;
        }

        let solid_min = coordinate(solid.min, axis);
        let solid_max = coordinate(solid.max, axis);
        if delta > 0.0 && current + half_axis <= solid_min && target + half_axis > solid_min {
            target = target.min(solid_min - half_axis);
        } else if delta < 0.0 && current - half_axis >= solid_max && target - half_axis < solid_max
        {
            target = target.max(solid_max + half_axis);
        }
    }

    if axis == 0 {
        position.x = target;
    } else {
        position.y = target;
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::prelude::*;

    use super::{
        PlayerBody, PlayerFacing, PlayerMovementSegment, PlayerProposal, PlayerSpriteAnimation,
        advance_player_sprite_animation, animate_player_sprites, move_players, player_sprite_index,
        players_overlap, resolve_pair_movement_with_camera, resolve_player_movement,
        sprite_rotation,
    };

    #[test]
    fn sprite_sheet_rows_select_witch_then_druid() {
        assert_eq!(player_sprite_index(CharacterKind::Witch, 0), 0);
        assert_eq!(player_sprite_index(CharacterKind::Witch, 3), 3);
        assert_eq!(player_sprite_index(CharacterKind::Druid, 0), 4);
        assert_eq!(player_sprite_index(CharacterKind::Druid, 3), 7);
    }

    #[test]
    fn sprite_rotation_follows_top_down_movement_direction() {
        let half_pi = std::f32::consts::FRAC_PI_2;
        assert!(sprite_rotation(CharacterKind::Druid, Vec2::Y).abs() < 0.001);
        assert!((sprite_rotation(CharacterKind::Druid, Vec2::X) + half_pi).abs() < 0.001);
        assert!(
            (sprite_rotation(CharacterKind::Druid, Vec2::NEG_Y) + std::f32::consts::PI).abs()
                < 0.001
        );
        assert!((sprite_rotation(CharacterKind::Druid, Vec2::NEG_X) - half_pi).abs() < 0.001);
        assert!(
            (sprite_rotation(CharacterKind::Witch, Vec2::Y) - std::f32::consts::PI).abs() < 0.001
        );
    }

    #[test]
    fn walking_cycles_frames_and_stopping_restores_idle() {
        let mut animation = PlayerSpriteAnimation::default();
        advance_player_sprite_animation(&mut animation, true, 0.0);
        assert_eq!(animation.frame_index, 1);
        advance_player_sprite_animation(&mut animation, true, 0.12);
        assert_eq!(animation.frame_index, 2);
        advance_player_sprite_animation(&mut animation, true, 0.12);
        assert_eq!(animation.frame_index, 3);
        advance_player_sprite_animation(&mut animation, true, 0.12);
        assert_eq!(animation.frame_index, 1);
        advance_player_sprite_animation(&mut animation, false, 0.0);
        assert_eq!(animation.frame_index, 0);
        assert_eq!(animation.frame_elapsed_seconds, 0.0);
    }

    #[test]
    fn sprite_animation_rotates_while_moving_and_keeps_facing_when_idle() {
        let mut app = App::new();
        app.insert_resource(Time::<Virtual>::default())
            .add_systems(Update, animate_player_sprites);
        let player = app
            .world_mut()
            .spawn((
                PlayerIdentity::for_player(PlayerId::One),
                PlayerFacing(Vec2::X),
                PlayerMovementSegment {
                    start: Vec2::ZERO,
                    end: Vec2::X,
                },
                PlayerSpriteAnimation::default(),
                Sprite::from_atlas_image(
                    Handle::default(),
                    TextureAtlas {
                        layout: Handle::default(),
                        index: 0,
                    },
                ),
                Transform::default(),
            ))
            .id();

        app.update();

        let transform = app.world().get::<Transform>(player).unwrap();
        assert!(
            (transform.rotation.to_euler(EulerRot::ZYX).0 - std::f32::consts::FRAC_PI_2).abs()
                < 0.001
        );
        assert_eq!(
            app.world()
                .get::<Sprite>(player)
                .unwrap()
                .texture_atlas
                .as_ref()
                .unwrap()
                .index,
            1
        );

        app.world_mut()
            .get_mut::<PlayerMovementSegment>(player)
            .unwrap()
            .end = Vec2::ZERO;
        app.update();

        let transform = app.world().get::<Transform>(player).unwrap();
        assert!(
            (transform.rotation.to_euler(EulerRot::ZYX).0 - std::f32::consts::FRAC_PI_2).abs()
                < 0.001
        );
        assert_eq!(
            app.world()
                .get::<Sprite>(player)
                .unwrap()
                .texture_atlas
                .as_ref()
                .unwrap()
                .index,
            0
        );
    }
    use crate::{
        input::MappedMovementIntent,
        model::{
            AbilityKind, AbilitySlot, AbilitySlots, CharacterKind, GameTuning, LevelId, PlayerId,
            PlayerIdentity, StableObjectId,
        },
        world::level::{
            BarrierGeometry, CollisionGeometry, DoorGeometry, LevelDefinition, TraversalRect,
            WorldRect,
        },
    };

    #[test]
    fn movement_system_moves_each_player_with_its_own_intent() {
        let mut intents = MappedMovementIntent::default();
        intents.set_for_test(PlayerId::One, Vec2::X);
        intents.set_for_test(PlayerId::Two, Vec2::NEG_Y);
        let mut app = App::new();
        app.insert_resource(GameTuning::default())
            .insert_resource(Time::<Virtual>::default())
            .insert_resource(intents)
            .insert_resource(CollisionGeometry::default())
            .add_systems(Update, move_players);
        let witch = app
            .world_mut()
            .spawn((
                PlayerIdentity::for_player(PlayerId::One),
                PlayerBody {
                    half_extents: Vec2::splat(16.0),
                },
                Transform::default(),
                PlayerFacing::default(),
                PlayerMovementSegment::default(),
            ))
            .id();
        let druid = app
            .world_mut()
            .spawn((
                PlayerIdentity::for_player(PlayerId::Two),
                PlayerBody {
                    half_extents: Vec2::splat(16.0),
                },
                Transform::from_xyz(128.0, 0.0, 2.0),
                PlayerFacing::default(),
                PlayerMovementSegment::default(),
            ))
            .id();

        app.world_mut()
            .resource_mut::<Time<Virtual>>()
            .advance_by(Duration::from_millis(250));
        app.update();

        let world = app.world_mut();
        assert_eq!(world.get::<Transform>(witch).unwrap().translation.x, 32.0);
        assert_eq!(world.get::<Transform>(druid).unwrap().translation.y, -32.0);
        assert_eq!(world.get::<PlayerFacing>(witch).unwrap().0, Vec2::X);
        assert_eq!(world.get::<PlayerFacing>(druid).unwrap().0, Vec2::NEG_Y);
        assert_eq!(
            world.get::<PlayerMovementSegment>(witch).unwrap(),
            &PlayerMovementSegment {
                start: Vec2::ZERO,
                end: Vec2::X * 32.0,
            }
        );
        assert_eq!(
            world.get::<PlayerMovementSegment>(druid).unwrap(),
            &PlayerMovementSegment {
                start: Vec2::new(128.0, 0.0),
                end: Vec2::new(128.0, -32.0),
            }
        );

        app.world_mut()
            .resource_mut::<MappedMovementIntent>()
            .set_for_test(PlayerId::One, Vec2::ZERO);
        app.world_mut()
            .resource_mut::<Time<Virtual>>()
            .advance_by(Duration::from_millis(250));
        app.update();
        assert_eq!(app.world().get::<PlayerFacing>(witch).unwrap().0, Vec2::X);
    }

    #[test]
    fn diagonal_motion_is_normalized_and_distance_is_frame_rate_independent() {
        let geometry = CollisionGeometry::default();
        let diagonal = resolve_isolated(Vec2::ZERO, Vec2::ONE.normalize() * 128.0, &geometry);
        assert!((diagonal.length() - 128.0).abs() < 0.001);

        let one_frame = resolve_isolated(Vec2::ZERO, Vec2::X * 128.0, &geometry);
        let mut sixty_frames = Vec2::ZERO;
        for _ in 0..60 {
            sixty_frames = resolve_isolated(sixty_frames, Vec2::X * (128.0 / 60.0), &geometry);
        }
        assert!((one_frame.x - sixty_frames.x).abs() < 0.001);
    }

    #[test]
    fn fast_motion_stops_at_solid_walls_and_world_bounds() {
        let geometry = CollisionGeometry {
            bounds: Some(WorldRect {
                min: Vec2::splat(-100.0),
                max: Vec2::splat(100.0),
            }),
            solids: vec![WorldRect {
                min: Vec2::new(20.0, -20.0),
                max: Vec2::new(40.0, 20.0),
            }],
            barriers: vec![],
            doors: vec![],
            traversals: vec![],
        };
        let half_extents = Vec2::splat(4.0);

        assert_eq!(
            resolve_player_movement(
                Vec2::ZERO,
                Vec2::new(1000.0, 0.0),
                CharacterKind::Witch,
                half_extents,
                &geometry,
            ),
            Vec2::new(16.0, 0.0)
        );
        assert_eq!(
            resolve_player_movement(
                Vec2::ZERO,
                Vec2::new(-1000.0, 0.0),
                CharacterKind::Witch,
                half_extents,
                &geometry,
            ),
            Vec2::new(-96.0, 0.0)
        );
        assert_eq!(
            resolve_player_movement(
                Vec2::ZERO,
                Vec2::new(0.0, -24.0),
                CharacterKind::Witch,
                half_extents,
                &geometry,
            ),
            Vec2::new(0.0, -24.0)
        );
    }

    #[test]
    fn active_barrier_blocks_movement_until_its_geometry_is_removed() {
        let mut geometry = CollisionGeometry {
            bounds: None,
            solids: vec![],
            barriers: vec![BarrierGeometry {
                id: StableObjectId::new(LevelId::new(1), 5),
                color: AbilityKind::RedFireball,
                bounds: WorldRect {
                    min: Vec2::new(20.0, -20.0),
                    max: Vec2::new(40.0, 20.0),
                },
            }],
            doors: vec![],
            traversals: vec![],
        };

        let blocked = resolve_player_movement(
            Vec2::ZERO,
            Vec2::new(100.0, 0.0),
            CharacterKind::Witch,
            Vec2::splat(4.0),
            &geometry,
        );
        assert_eq!(blocked, Vec2::new(16.0, 0.0));

        geometry.barriers.clear();
        let opened = resolve_player_movement(
            Vec2::ZERO,
            Vec2::new(100.0, 0.0),
            CharacterKind::Witch,
            Vec2::splat(4.0),
            &geometry,
        );
        assert_eq!(opened, Vec2::new(100.0, 0.0));
    }

    #[test]
    fn closed_door_blocks_player_movement_until_its_geometry_is_removed() {
        let id = StableObjectId::new(LevelId::new(1), 8);
        let mut geometry = CollisionGeometry {
            bounds: None,
            solids: vec![],
            barriers: vec![],
            doors: vec![DoorGeometry {
                id,
                bounds: WorldRect {
                    min: Vec2::new(20.0, -20.0),
                    max: Vec2::new(40.0, 20.0),
                },
            }],
            traversals: vec![],
        };
        let blocked = resolve_player_movement(
            Vec2::ZERO,
            Vec2::new(100.0, 0.0),
            CharacterKind::Witch,
            Vec2::splat(4.0),
            &geometry,
        );
        assert_eq!(blocked, Vec2::new(16.0, 0.0));

        geometry.doors.clear();
        let opened = resolve_player_movement(
            Vec2::ZERO,
            Vec2::new(100.0, 0.0),
            CharacterKind::Witch,
            Vec2::splat(4.0),
            &geometry,
        );
        assert_eq!(opened, Vec2::new(100.0, 0.0));
    }

    #[test]
    fn diagonal_corner_motion_slides_without_entering_solid() {
        let solid = WorldRect {
            min: Vec2::splat(20.0),
            max: Vec2::splat(40.0),
        };
        let geometry = CollisionGeometry {
            bounds: None,
            solids: vec![solid],
            barriers: vec![],
            doors: vec![],
            traversals: vec![],
        };
        let position = resolve_player_movement(
            Vec2::ZERO,
            Vec2::splat(50.0),
            CharacterKind::Witch,
            Vec2::splat(4.0),
            &geometry,
        );

        assert!(position.x > solid.max.x || position.y + 4.0 <= solid.min.y);
        assert!(
            position.x + 4.0 <= solid.min.x
                || position.x - 4.0 >= solid.max.x
                || position.y + 4.0 <= solid.min.y
                || position.y - 4.0 >= solid.max.y
        );
    }

    #[test]
    fn traversal_masks_allow_only_the_matching_character() {
        for (character, allowed_character, should_cross) in [
            (CharacterKind::Witch, CharacterKind::Witch, true),
            (CharacterKind::Witch, CharacterKind::Druid, false),
            (CharacterKind::Druid, CharacterKind::Witch, false),
            (CharacterKind::Druid, CharacterKind::Druid, true),
        ] {
            let geometry = CollisionGeometry {
                bounds: None,
                solids: vec![],
                barriers: vec![],
                doors: vec![],
                traversals: vec![TraversalRect {
                    allowed_character,
                    bounds: WorldRect {
                        min: Vec2::new(20.0, -20.0),
                        max: Vec2::new(40.0, 20.0),
                    },
                }],
            };
            let position = resolve_player_movement(
                Vec2::ZERO,
                Vec2::new(50.0, 0.0),
                character,
                Vec2::splat(4.0),
                &geometry,
            );

            assert_eq!(position.x > 40.0, should_cross);
        }
    }

    #[test]
    fn level_001_uses_authored_solids_traversals_and_world_bounds() {
        let level = LevelDefinition::load_validated(
            "assets/levels/level-001.tmx",
            &["invert_controls", "swap_abilities"],
            &["intro_default"],
        )
        .expect("production level should validate");
        let mut geometry = level.collision_geometry();
        geometry.barriers.clear();
        let half_extents = Vec2::splat(16.0);
        let bounds = geometry.bounds.unwrap();
        let solid = geometry
            .solids
            .iter()
            .copied()
            .find(|solid| {
                solid.min.x > bounds.min.x
                    && solid.max.x < bounds.max.x
                    && solid.min.y > bounds.min.y
                    && solid.max.y < bounds.max.y
            })
            .expect("level should contain an interior solid");
        let solid_start = Vec2::new(solid.min.x - 64.0, (solid.min.y + solid.max.y) / 2.0);
        let stopped = resolve_player_movement(
            solid_start,
            Vec2::new(128.0, 0.0),
            CharacterKind::Witch,
            half_extents,
            &geometry,
        );
        assert!((stopped.x + half_extents.x - solid.min.x).abs() < 0.001);

        for traversal in &geometry.traversals {
            let start = Vec2::new(
                traversal.bounds.min.x - 64.0,
                (traversal.bounds.min.y + traversal.bounds.max.y) / 2.0,
            );
            let delta = Vec2::new(traversal.bounds.max.x - start.x + 64.0, 0.0);
            let allowed = resolve_player_movement(
                start,
                delta,
                traversal.allowed_character,
                half_extents,
                &geometry,
            );
            let other = match traversal.allowed_character {
                CharacterKind::Witch => CharacterKind::Druid,
                CharacterKind::Druid => CharacterKind::Witch,
            };
            let blocked = resolve_player_movement(start, delta, other, half_extents, &geometry);

            assert!(allowed.x > traversal.bounds.max.x);
            assert!((blocked.x + half_extents.x - traversal.bounds.min.x).abs() < 0.001);
        }

        let edge = resolve_player_movement(
            Vec2::new(bounds.max.x - 64.0, 0.0),
            Vec2::new(128.0, 0.0),
            CharacterKind::Witch,
            half_extents,
            &geometry,
        );
        assert_eq!(edge.x, bounds.max.x - half_extents.x);
    }

    #[test]
    fn forbidden_traversal_cannot_be_entered_diagonally_or_changed_by_ability_slots() {
        let geometry = CollisionGeometry {
            bounds: None,
            solids: vec![],
            barriers: vec![],
            doors: vec![],
            traversals: vec![TraversalRect {
                allowed_character: CharacterKind::Witch,
                bounds: WorldRect {
                    min: Vec2::splat(20.0),
                    max: Vec2::splat(40.0),
                },
            }],
        };
        let identity = PlayerIdentity::for_player(PlayerId::Two);
        let before = resolve_player_movement(
            Vec2::ZERO,
            Vec2::splat(50.0),
            identity.character(),
            Vec2::splat(4.0),
            &geometry,
        );
        let mut abilities = AbilitySlots::starting_for(identity.character());
        abilities.set(AbilitySlot::One, Some(AbilityKind::RedFireball));
        let after = resolve_player_movement(
            Vec2::ZERO,
            Vec2::splat(50.0),
            identity.character(),
            Vec2::splat(4.0),
            &geometry,
        );

        assert_eq!(before, after);
        assert!(
            before.x + 4.0 <= 20.0
                || before.x - 4.0 >= 40.0
                || before.y + 4.0 <= 20.0
                || before.y - 4.0 >= 40.0
        );
    }

    #[test]
    fn head_on_contact_blocks_both_players_and_retreat_remains_possible() {
        let touching = [
            proposal(
                CharacterKind::Witch,
                Vec2::new(-16.0, 0.0),
                Vec2::new(32.0, 0.0),
            ),
            proposal(
                CharacterKind::Druid,
                Vec2::new(16.0, 0.0),
                Vec2::new(-32.0, 0.0),
            ),
        ];
        let stopped =
            resolve_pair_movement_with_camera(touching, &CollisionGeometry::default(), 0.0, 0.0);
        assert!((stopped[0].x + 16.0).abs() < 0.001);
        assert!((stopped[1].x - 16.0).abs() < 0.001);

        let retreat = [
            proposal(CharacterKind::Witch, stopped[0], Vec2::new(-32.0, 0.0)),
            proposal(CharacterKind::Druid, stopped[1], Vec2::ZERO),
        ];
        let separated =
            resolve_pair_movement_with_camera(retreat, &CollisionGeometry::default(), 0.0, 0.0);
        assert_eq!(separated, [Vec2::new(-48.0, 0.0), Vec2::new(16.0, 0.0)]);
    }

    #[test]
    fn pair_resolution_is_order_independent_and_never_leaves_overlap() {
        let proposals = [
            proposal(
                CharacterKind::Witch,
                Vec2::new(-32.0, 0.0),
                Vec2::new(48.0, 0.0),
            ),
            proposal(
                CharacterKind::Druid,
                Vec2::new(32.0, 0.0),
                Vec2::new(-48.0, 0.0),
            ),
        ];
        let geometry = CollisionGeometry::default();
        let normal_order = resolve_pair_movement_with_camera(proposals, &geometry, 0.0, 0.0);
        let reversed_order =
            resolve_pair_movement_with_camera([proposals[1], proposals[0]], &geometry, 0.0, 0.0);
        assert!((normal_order[0] - reversed_order[1]).length() < 0.001);
        assert!((normal_order[1] - reversed_order[0]).length() < 0.001);

        let mut positions = [proposals[0].start, proposals[1].start];
        for _ in 0..10 {
            let step = [
                proposal(CharacterKind::Witch, positions[0], Vec2::new(8.0, 0.0)),
                proposal(CharacterKind::Druid, positions[1], Vec2::new(-8.0, 0.0)),
            ];
            positions = resolve_pair_movement_with_camera(step, &geometry, 0.0, 0.0);
            assert!(!players_overlap(positions, step));
        }
        assert!((positions[1].x - positions[0].x - 32.0).abs() < 0.001);
    }

    #[test]
    fn outward_movement_stops_at_camera_limit_while_inward_movement_remains_free() {
        let geometry = CollisionGeometry {
            bounds: Some(WorldRect {
                min: Vec2::new(-200.0, -200.0),
                max: Vec2::new(200.0, 200.0),
            }),
            ..default()
        };
        let mut outward = [
            proposal(
                CharacterKind::Witch,
                Vec2::new(-50.0, -20.0),
                Vec2::new(5.0, -20.0),
            ),
            proposal(
                CharacterKind::Druid,
                Vec2::new(50.0, 20.0),
                Vec2::new(-5.0, 20.0),
            ),
        ];
        outward[0].half_extents.y = 10.0;
        outward[1].half_extents.y = 10.0;

        let stopped = resolve_pair_movement_with_camera(outward, &geometry, 100.0, 10.0);
        assert!(stopped[1].y - stopped[0].y <= 60.001, "{stopped:?}");
        assert!(stopped[0].x > outward[0].start.x);
        assert!(stopped[1].x < outward[1].start.x);
        assert!(stopped[0].y < -20.0);
        assert!(stopped[1].y > 20.0);

        let inward = [
            proposal(
                CharacterKind::Witch,
                Vec2::new(-50.0, -28.0),
                Vec2::new(0.0, 8.0),
            ),
            proposal(
                CharacterKind::Druid,
                Vec2::new(50.0, 28.0),
                Vec2::new(0.0, -8.0),
            ),
        ];
        let reunited = resolve_pair_movement_with_camera(inward, &geometry, 100.0, 10.0);
        assert_eq!(reunited, [Vec2::new(-50.0, -20.0), Vec2::new(50.0, 20.0)]);
    }

    #[test]
    fn camera_constraint_keeps_wall_collision_and_does_not_teleport_players() {
        let geometry = CollisionGeometry {
            bounds: Some(WorldRect {
                min: Vec2::new(-200.0, -200.0),
                max: Vec2::new(200.0, 200.0),
            }),
            solids: vec![WorldRect {
                min: Vec2::new(-40.0, -100.0),
                max: Vec2::new(-20.0, 100.0),
            }],
            barriers: vec![],
            doors: vec![],
            traversals: vec![],
        };
        let mut proposals = [
            proposal(
                CharacterKind::Witch,
                Vec2::new(-50.0, -28.0),
                Vec2::new(100.0, -20.0),
            ),
            proposal(
                CharacterKind::Druid,
                Vec2::new(50.0, 28.0),
                Vec2::new(0.0, 20.0),
            ),
        ];
        proposals[0].half_extents = Vec2::new(4.0, 10.0);
        proposals[1].half_extents = Vec2::new(4.0, 10.0);

        let resolved = resolve_pair_movement_with_camera(proposals, &geometry, 100.0, 10.0);
        assert!(resolved[0].x + 4.0 <= -40.0);
        assert!(resolved[1].y - proposals[1].start.y <= 20.0);
        assert!(resolved[0].y >= proposals[0].start.y - 20.0);
        assert!(resolved[1].y <= proposals[1].start.y + 20.0);
    }

    fn proposal(character: CharacterKind, start: Vec2, delta: Vec2) -> PlayerProposal {
        PlayerProposal {
            character,
            start,
            delta,
            half_extents: Vec2::splat(16.0),
        }
    }

    fn resolve_isolated(start: Vec2, delta: Vec2, geometry: &CollisionGeometry) -> Vec2 {
        resolve_pair_movement_with_camera(
            [
                proposal(CharacterKind::Witch, start, delta),
                proposal(CharacterKind::Druid, Vec2::splat(1000.0), Vec2::ZERO),
            ],
            geometry,
            0.0,
            0.0,
        )[0]
    }
}
