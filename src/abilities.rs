use std::collections::HashSet;

use bevy::prelude::*;

use crate::{
    input::{ActionEdge, SemanticAction, SemanticActionBuffer},
    model::{
        AbilityKind, AbilitySlot, AbilitySlots, CharacterKind, GameTuning, PlayerId,
        PlayerIdentity, StableObjectId,
    },
    player::PlayerFacing,
    state::{GameState, GameplaySet},
    world::level::{BarrierState, CollisionGeometry, WorldRect},
};

const PROJECTILE_HALF_EXTENTS: Vec2 = Vec2::splat(6.0);
const PROJECTILE_CONTACT_OFFSET: f32 = 1.0;

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct AbilityResources {
    pub mana_percent: f32,
    pub cooldown_remaining_seconds: f32,
}

impl AbilityResources {
    pub fn full(tuning: &GameTuning) -> Self {
        Self {
            mana_percent: tuning.mana_max_percent,
            cooldown_remaining_seconds: 0.0,
        }
    }

    pub fn try_cast(&mut self, tuning: &GameTuning) -> bool {
        if self.mana_percent < tuning.mana_cost_percent || self.cooldown_remaining_seconds > 0.0 {
            return false;
        }

        self.mana_percent -= tuning.mana_cost_percent;
        self.cooldown_remaining_seconds = tuning.cast_cooldown_seconds;
        true
    }

    fn advance(&mut self, delta_seconds: f32, tuning: &GameTuning) {
        self.mana_percent = (self.mana_percent
            + tuning.mana_regeneration_percent_per_second * delta_seconds)
            .min(tuning.mana_max_percent);
        self.cooldown_remaining_seconds =
            (self.cooldown_remaining_seconds - delta_seconds).max(0.0);
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Projectile {
    pub owner: PlayerId,
    pub ability: AbilityKind,
    pub direction: Vec2,
    pub has_reflected: bool,
    pub remaining_range_world_units: f32,
    pub remaining_lifetime_seconds: f32,
}

#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub(crate) enum AbilityOutcome {
    Cast(AbilityKind),
    Reflected,
    BarrierDestroyed,
}

pub struct AbilityPlugin;

impl Plugin for AbilityPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SemanticActionBuffer>()
            .add_message::<AbilityOutcome>()
            .add_systems(
                Update,
                (
                    advance_player_ability_resources,
                    advance_projectiles,
                    resolve_cast_intents,
                )
                    .chain()
                    .in_set(GameplaySet::AbilityResolution),
            )
            .add_systems(OnEnter(GameState::Lobby), clear_projectiles)
            .add_systems(OnEnter(GameState::Complete), clear_projectiles)
            .add_systems(OnEnter(GameState::Loading), clear_projectiles);
    }
}

fn advance_player_ability_resources(
    time: Res<Time<Virtual>>,
    tuning: Res<GameTuning>,
    mut players: Query<&mut AbilityResources>,
) {
    for mut resources in &mut players {
        resources.advance(time.delta_secs(), &tuning);
    }
}

fn resolve_cast_intents(
    mut commands: Commands,
    mut outcomes: MessageWriter<AbilityOutcome>,
    tuning: Res<GameTuning>,
    mut actions: ResMut<SemanticActionBuffer>,
    mut players: Query<(
        &PlayerIdentity,
        &AbilitySlots,
        &mut AbilityResources,
        &PlayerFacing,
        &Transform,
    )>,
) {
    for ActionEdge { player, .. } in actions.take_action(SemanticAction::Cast) {
        let Some((_, slots, mut resources, facing, transform)) = players
            .iter_mut()
            .find(|(identity, ..)| identity.player_id() == player)
        else {
            continue;
        };
        let Some(ability) = slots.get(AbilitySlot::One) else {
            continue;
        };
        if !resources.try_cast(&tuning) {
            continue;
        }

        let direction = if facing.0 == Vec2::ZERO {
            Vec2::Y
        } else {
            facing.0.normalize()
        };
        spawn_projectile(
            &mut commands,
            player,
            ability,
            direction,
            transform.translation,
            &tuning,
        );
        outcomes.write(AbilityOutcome::Cast(ability));
    }
}

fn spawn_projectile(
    commands: &mut Commands,
    owner: PlayerId,
    ability: AbilityKind,
    direction: Vec2,
    position: Vec3,
    tuning: &GameTuning,
) {
    let (name, color) = match ability {
        AbilityKind::RedFireball => ("Red fireball", Color::srgb(0.95, 0.18, 0.15)),
        AbilityKind::BlueFireball => ("Blue fireball", Color::srgb(0.2, 0.45, 0.98)),
    };
    commands.spawn((
        Name::new(name),
        Projectile {
            owner,
            ability,
            direction,
            has_reflected: false,
            remaining_range_world_units: tuning.projectile_range_tiles
                * tuning.tile_size_world_units,
            remaining_lifetime_seconds: tuning.projectile_lifetime_gameplay_seconds,
        },
        Sprite::from_color(color, Vec2::splat(12.0)),
        Transform::from_translation(position + Vec3::Z),
    ));
}

fn advance_projectiles(
    mut commands: Commands,
    mut outcomes: MessageWriter<AbilityOutcome>,
    time: Res<Time<Virtual>>,
    tuning: Res<GameTuning>,
    mut geometry: ResMut<CollisionGeometry>,
    barriers: Query<(Entity, &BarrierState)>,
    mut projectiles: Query<(Entity, &mut Projectile, &mut Transform)>,
) {
    let mut projectile_despawns = Vec::new();
    let mut barrier_despawns = HashSet::new();
    for (entity, mut projectile, mut transform) in &mut projectiles {
        match advance_projectile(
            &mut projectile,
            &mut transform,
            time.delta_secs(),
            &tuning,
            &geometry,
        ) {
            ProjectileAdvance::Continue => {}
            ProjectileAdvance::Reflected => {
                outcomes.write(AbilityOutcome::Reflected);
            }
            ProjectileAdvance::Expired => projectile_despawns.push(entity),
            ProjectileAdvance::Hit(hit) => {
                projectile_despawns.push(entity);
                let ProjectileHitTarget::Barrier { id, color } = hit.target else {
                    continue;
                };
                if color == projectile.ability && barrier_despawns.insert(id) {
                    outcomes.write(AbilityOutcome::BarrierDestroyed);
                }
            }
        }
    }

    for (entity, barrier) in &barriers {
        if barrier_despawns.contains(&barrier.id) {
            commands.entity(entity).despawn();
        }
    }
    if !barrier_despawns.is_empty() {
        geometry
            .barriers
            .retain(|barrier| !barrier_despawns.contains(&barrier.id));
    }
    for entity in projectile_despawns {
        commands.entity(entity).despawn();
    }
}

fn clear_projectiles(mut commands: Commands, projectiles: Query<Entity, With<Projectile>>) {
    for entity in &projectiles {
        commands.entity(entity).despawn();
    }
}

fn advance_projectile(
    projectile: &mut Projectile,
    transform: &mut Transform,
    delta_seconds: f32,
    tuning: &GameTuning,
    geometry: &CollisionGeometry,
) -> ProjectileAdvance {
    let travel_time = delta_seconds.min(projectile.remaining_lifetime_seconds);
    let travel_distance =
        (tuning.projectile_speed_tiles_per_second * tuning.tile_size_world_units * travel_time)
            .min(projectile.remaining_range_world_units);
    let start = transform.translation.truncate();
    let delta = projectile.direction * travel_distance;
    if let Some(hit) = first_projectile_hit(
        start,
        delta,
        geometry,
        PROJECTILE_HALF_EXTENTS,
        projectile.owner.character(),
    ) {
        transform.translation.x = start.x + delta.x * hit.fraction;
        transform.translation.y = start.y + delta.y * hit.fraction;
        projectile.remaining_range_world_units -= travel_distance * hit.fraction;
        projectile.remaining_lifetime_seconds =
            (projectile.remaining_lifetime_seconds - delta_seconds).max(0.0);
        let wrong_color_barrier = matches!(
            hit.target,
            ProjectileHitTarget::Barrier { color, .. } if color != projectile.ability
        );
        if wrong_color_barrier && !projectile.has_reflected && hit.normal != Vec2::ZERO {
            projectile.direction = reflect_direction(projectile.direction, hit.normal);
            projectile.has_reflected = true;
            transform.translation.x += hit.normal.x * PROJECTILE_CONTACT_OFFSET;
            transform.translation.y += hit.normal.y * PROJECTILE_CONTACT_OFFSET;
            projectile.remaining_range_world_units =
                (projectile.remaining_range_world_units - PROJECTILE_CONTACT_OFFSET).max(0.0);
            if projectile.remaining_range_world_units > 0.0
                && projectile.remaining_lifetime_seconds > 0.0
            {
                return ProjectileAdvance::Reflected;
            }
            return ProjectileAdvance::Expired;
        }
        return ProjectileAdvance::Hit(hit);
    }

    transform.translation += delta.extend(0.0);
    projectile.remaining_range_world_units -= travel_distance;
    projectile.remaining_lifetime_seconds =
        (projectile.remaining_lifetime_seconds - delta_seconds).max(0.0);
    if projectile.remaining_range_world_units > 0.0 && projectile.remaining_lifetime_seconds > 0.0 {
        ProjectileAdvance::Continue
    } else {
        ProjectileAdvance::Expired
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum ProjectileAdvance {
    Continue,
    Reflected,
    Expired,
    Hit(ProjectileHit),
}

fn reflect_direction(direction: Vec2, normal: Vec2) -> Vec2 {
    let normal = normal.normalize_or_zero();
    (direction - 2.0 * direction.dot(normal) * normal).normalize_or_zero()
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum ProjectileHitTarget {
    Solid(usize),
    Traversal(usize),
    Barrier {
        id: StableObjectId,
        color: AbilityKind,
    },
    Bounds,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct ProjectileHit {
    fraction: f32,
    normal: Vec2,
    target: ProjectileHitTarget,
}

fn first_projectile_hit(
    start: Vec2,
    delta: Vec2,
    geometry: &CollisionGeometry,
    half_extents: Vec2,
    character: CharacterKind,
) -> Option<ProjectileHit> {
    let mut earliest = None;
    for (index, solid) in geometry
        .solids
        .iter()
        .chain(geometry.doors.iter().map(|door| &door.bounds))
        .enumerate()
    {
        let expanded = WorldRect {
            min: solid.min - half_extents,
            max: solid.max + half_extents,
        };
        if let Some((fraction, normal)) = sweep_point_against_rect(start, delta, expanded) {
            let hit = ProjectileHit {
                fraction,
                normal,
                target: ProjectileHitTarget::Solid(index),
            };
            if earliest.is_none_or(|current: ProjectileHit| projectile_hit_precedes(hit, current)) {
                earliest = Some(hit);
            }
        }
    }

    for (index, traversal) in geometry.traversals.iter().enumerate() {
        if traversal.allowed_character == character {
            continue;
        }
        let expanded = WorldRect {
            min: traversal.bounds.min - half_extents,
            max: traversal.bounds.max + half_extents,
        };
        if let Some((fraction, normal)) = sweep_point_against_rect(start, delta, expanded) {
            let hit = ProjectileHit {
                fraction,
                normal,
                target: ProjectileHitTarget::Traversal(index),
            };
            if earliest.is_none_or(|current: ProjectileHit| projectile_hit_precedes(hit, current)) {
                earliest = Some(hit);
            }
        }
    }

    for barrier in &geometry.barriers {
        let expanded = WorldRect {
            min: barrier.bounds.min - half_extents,
            max: barrier.bounds.max + half_extents,
        };
        if let Some((fraction, normal)) = sweep_point_against_rect(start, delta, expanded) {
            let hit = ProjectileHit {
                fraction,
                normal,
                target: ProjectileHitTarget::Barrier {
                    id: barrier.id,
                    color: barrier.color,
                },
            };
            if earliest.is_none_or(|current: ProjectileHit| projectile_hit_precedes(hit, current)) {
                earliest = Some(hit);
            }
        }
    }

    if let Some(bounds) = geometry.bounds {
        let allowed = WorldRect {
            min: bounds.min + half_extents,
            max: bounds.max - half_extents,
        };
        if let Some((fraction, normal)) = sweep_point_out_of_rect(start, delta, allowed) {
            let hit = ProjectileHit {
                fraction,
                normal,
                target: ProjectileHitTarget::Bounds,
            };
            if earliest.is_none_or(|current| projectile_hit_precedes(hit, current)) {
                earliest = Some(hit);
            }
        }
    }

    earliest
}

fn projectile_hit_precedes(candidate: ProjectileHit, current: ProjectileHit) -> bool {
    candidate
        .fraction
        .total_cmp(&current.fraction)
        .then_with(|| {
            projectile_hit_target_order(candidate.target)
                .cmp(&projectile_hit_target_order(current.target))
        })
        .is_lt()
}

fn projectile_hit_target_order(target: ProjectileHitTarget) -> (u8, usize, u32) {
    match target {
        ProjectileHitTarget::Solid(index) => (0, index, 0),
        ProjectileHitTarget::Traversal(index) => (1, index, 0),
        ProjectileHitTarget::Barrier { id, .. } => (2, id.level().get() as usize, id.object()),
        ProjectileHitTarget::Bounds => (3, 0, 0),
    }
}

fn sweep_point_against_rect(start: Vec2, delta: Vec2, rect: WorldRect) -> Option<(f32, Vec2)> {
    let mut entry = f32::NEG_INFINITY;
    let mut exit = f32::INFINITY;
    let mut normal = Vec2::ZERO;

    for axis in 0..2 {
        let origin = start[axis];
        let movement = delta[axis];
        let min = rect.min[axis];
        let max = rect.max[axis];
        if movement.abs() <= f32::EPSILON {
            if origin < min || origin > max {
                return None;
            }
            continue;
        }

        let near = (min - origin) / movement;
        let far = (max - origin) / movement;
        let (axis_entry, axis_exit, axis_normal) = if near <= far {
            (near, far, -Vec2::AXES[axis])
        } else {
            (far, near, Vec2::AXES[axis])
        };
        if axis_entry > entry {
            entry = axis_entry;
            normal = axis_normal;
        }
        exit = exit.min(axis_exit);
        if entry > exit {
            return None;
        }
    }

    if exit < 0.0 || entry > 1.0 {
        return None;
    }
    Some((entry.max(0.0), normal))
}

fn sweep_point_out_of_rect(start: Vec2, delta: Vec2, rect: WorldRect) -> Option<(f32, Vec2)> {
    if start.x < rect.min.x || start.x > rect.max.x || start.y < rect.min.y || start.y > rect.max.y
    {
        return Some((0.0, Vec2::ZERO));
    }

    let end = start + delta;
    let mut earliest: Option<(f32, Vec2)> = None;
    for axis in 0..2 {
        let movement = delta[axis];
        let (crosses, boundary, normal) = if movement > 0.0 {
            (
                end[axis] > rect.max[axis],
                rect.max[axis],
                -Vec2::AXES[axis],
            )
        } else if movement < 0.0 {
            (end[axis] < rect.min[axis], rect.min[axis], Vec2::AXES[axis])
        } else {
            (false, 0.0, Vec2::ZERO)
        };
        if !crosses {
            continue;
        }
        let hit = ((boundary - start[axis]) / movement, normal);
        if earliest.is_none_or(|current| hit.0.total_cmp(&current.0).is_lt()) {
            earliest = Some(hit);
        }
    }
    earliest
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::{prelude::*, state::app::StatesPlugin};

    use super::{
        AbilityOutcome, AbilityPlugin, AbilityResources, Projectile, ProjectileAdvance,
        ProjectileHitTarget, advance_projectile, first_projectile_hit, reflect_direction,
    };
    use crate::{
        input::{ActionEdge, SemanticAction, SemanticActionBuffer},
        model::{
            AbilityKind, AbilitySlot, AbilitySlots, CharacterKind, GameTuning, LevelId, PlayerId,
            PlayerIdentity, StableObjectId,
        },
        player::{PlayerBody, PlayerFacing},
        state::{GameFlowPlugin, GameState},
        world::{
            level::{
                BarrierGeometry, BarrierState, CollisionGeometry, DoorGeometry, LevelDefinition,
                TraversalRect, WorldRect,
            },
            lifecycle::LevelOwned,
        },
    };

    fn outcomes(app: &App) -> Vec<AbilityOutcome> {
        app.world()
            .resource::<Messages<AbilityOutcome>>()
            .iter_current_update_messages()
            .copied()
            .collect()
    }

    fn ability_collision_test_app() -> App {
        let tuning = GameTuning::default();
        let mut app = App::new();
        app.add_plugins(StatesPlugin)
            .add_plugins(GameFlowPlugin)
            .insert_resource(tuning)
            .insert_resource(CollisionGeometry::default())
            .insert_resource(Time::<Virtual>::default())
            .add_plugins(AbilityPlugin);
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Loading);
        app.update();
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Playing);
        app.update();
        app
    }

    fn spawn_test_barrier(app: &mut App, object_id: u32, color: AbilityKind, min_x: f32) -> Entity {
        let id = StableObjectId::new(LevelId::new(1), object_id);
        let bounds = WorldRect {
            min: Vec2::new(min_x, -16.0),
            max: Vec2::new(min_x + 10.0, 16.0),
        };
        app.world_mut()
            .resource_mut::<CollisionGeometry>()
            .barriers
            .push(BarrierGeometry { id, color, bounds });
        let render_color = match color {
            AbilityKind::RedFireball => Color::srgb(0.82, 0.16, 0.14),
            AbilityKind::BlueFireball => Color::srgb(0.18, 0.35, 0.86),
        };
        let center = (bounds.min + bounds.max) / 2.0;
        app.world_mut()
            .spawn((
                LevelOwned,
                BarrierState { id, color },
                Sprite::from_color(render_color, bounds.max - bounds.min),
                Transform::from_translation(center.extend(1.0)),
            ))
            .id()
    }

    fn spawn_test_projectile(app: &mut App, owner: PlayerId, ability: AbilityKind) -> Entity {
        app.world_mut()
            .spawn((
                Projectile {
                    owner,
                    ability,
                    direction: Vec2::X,
                    has_reflected: false,
                    remaining_range_world_units: 1000.0,
                    remaining_lifetime_seconds: 5.0,
                },
                Transform::from_xyz(-100.0, 0.0, 2.0),
            ))
            .id()
    }

    fn advance_collision_test_app(app: &mut App) {
        app.world_mut()
            .resource_mut::<Time<Virtual>>()
            .advance_by(Duration::from_secs(1));
        app.update();
    }

    #[test]
    fn casts_reject_low_mana_or_cooldown_without_spending() {
        let tuning = GameTuning::default();
        let mut resources = AbilityResources::full(&tuning);
        resources.mana_percent = 9.0;
        let before = resources;

        assert!(!resources.try_cast(&tuning));
        assert_eq!(resources, before);

        resources.mana_percent = 50.0;
        resources.cooldown_remaining_seconds = 0.25;
        let before = resources;

        assert!(!resources.try_cast(&tuning));
        assert_eq!(resources, before);
    }

    #[test]
    fn exact_mana_threshold_spends_once_and_starts_configured_cooldown() {
        let tuning = GameTuning::default();
        let mut resources = AbilityResources::full(&tuning);
        resources.mana_percent = tuning.mana_cost_percent;

        assert!(resources.try_cast(&tuning));
        assert_eq!(resources.mana_percent, 0.0);
        assert_eq!(
            resources.cooldown_remaining_seconds,
            tuning.cast_cooldown_seconds
        );
        let after_cast = resources;
        assert!(!resources.try_cast(&tuning));
        assert_eq!(resources, after_cast);
    }

    #[test]
    fn independent_pools_regenerate_to_the_configured_cap() {
        let tuning = GameTuning::default();
        let mut witch = AbilityResources::full(&tuning);
        let druid = AbilityResources::full(&tuning);

        assert!(witch.try_cast(&tuning));
        assert_eq!(witch.mana_percent, 90.0);
        assert_eq!(druid.mana_percent, 100.0);
        witch.advance(10.0, &tuning);
        assert_eq!(witch.mana_percent, tuning.mana_max_percent);
        assert_eq!(witch.cooldown_remaining_seconds, 0.0);
    }

    #[test]
    fn cast_edges_use_facing_and_do_not_auto_fire() {
        let tuning = GameTuning::default();
        let mut app = App::new();
        app.add_plugins(StatesPlugin)
            .add_plugins(GameFlowPlugin)
            .insert_resource(tuning)
            .insert_resource(CollisionGeometry::default())
            .insert_resource(Time::<Virtual>::default())
            .add_plugins(AbilityPlugin);
        let witch = app
            .world_mut()
            .spawn((
                PlayerIdentity::for_player(PlayerId::One),
                AbilitySlots::starting_for(CharacterKind::Witch),
                AbilityResources::full(&tuning),
                PlayerFacing::default(),
                Transform::default(),
            ))
            .id();
        let druid = app
            .world_mut()
            .spawn((
                PlayerIdentity::for_player(PlayerId::Two),
                AbilitySlots::starting_for(CharacterKind::Druid),
                AbilityResources::full(&tuning),
                PlayerFacing(Vec2::X),
                Transform::from_xyz(64.0, 0.0, 2.0),
            ))
            .id();
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Loading);
        app.update();
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Playing);
        app.update();
        {
            let mut actions = app.world_mut().resource_mut::<SemanticActionBuffer>();
            actions.push_for_test(ActionEdge {
                player: PlayerId::One,
                action: SemanticAction::Cast,
            });
        }
        app.update();

        let mut query = app.world_mut().query::<&Projectile>();
        let projectiles: Vec<_> = query.iter(app.world()).copied().collect();
        assert_eq!(projectiles.len(), 1);
        assert_eq!(projectiles[0].owner, PlayerId::One);
        assert_eq!(projectiles[0].ability, AbilityKind::RedFireball);
        assert_eq!(projectiles[0].direction, Vec2::Y);
        assert_eq!(
            app.world()
                .get::<AbilityResources>(witch)
                .unwrap()
                .mana_percent,
            90.0
        );
        assert_eq!(
            app.world()
                .get::<AbilityResources>(druid)
                .unwrap()
                .mana_percent,
            100.0
        );

        app.world_mut()
            .resource_mut::<SemanticActionBuffer>()
            .push_for_test(ActionEdge {
                player: PlayerId::Two,
                action: SemanticAction::Cast,
            });
        app.update();
        let mut query = app.world_mut().query::<&Projectile>();
        let projectiles: Vec<_> = query.iter(app.world()).copied().collect();
        assert_eq!(projectiles.len(), 2);
        assert!(projectiles.iter().any(|projectile| {
            projectile.owner == PlayerId::Two
                && projectile.ability == AbilityKind::BlueFireball
                && projectile.direction == Vec2::X
        }));
        assert_eq!(
            app.world()
                .get::<AbilityResources>(druid)
                .unwrap()
                .mana_percent,
            90.0
        );

        app.update();
        let mut query = app.world_mut().query::<&Projectile>();
        assert_eq!(query.iter(app.world()).count(), 2);
    }

    #[test]
    fn cast_outcomes_follow_swapped_slots_and_skip_rejected_casts() {
        let mut app = ability_collision_test_app();
        let tuning = *app.world().resource::<GameTuning>();
        for (player, character) in [
            (PlayerId::One, CharacterKind::Druid),
            (PlayerId::Two, CharacterKind::Witch),
        ] {
            app.world_mut().spawn((
                PlayerIdentity::for_player(player),
                AbilitySlots::starting_for(character),
                AbilityResources::full(&tuning),
                PlayerFacing::default(),
                Transform::default(),
            ));
        }
        let cast_both = |app: &mut App| {
            let mut actions = app.world_mut().resource_mut::<SemanticActionBuffer>();
            for player in [PlayerId::One, PlayerId::Two] {
                actions.push_for_test(ActionEdge {
                    player,
                    action: SemanticAction::Cast,
                });
            }
        };
        cast_both(&mut app);
        app.update();
        assert_eq!(
            outcomes(&app),
            [
                AbilityOutcome::Cast(AbilityKind::BlueFireball),
                AbilityOutcome::Cast(AbilityKind::RedFireball),
            ]
        );
        cast_both(&mut app);
        app.update();
        assert!(outcomes(&app).is_empty());
    }

    #[test]
    fn projectiles_stop_at_range_and_lifetime_bounds() {
        let tuning = GameTuning::default();
        let mut ranged = Projectile {
            owner: PlayerId::One,
            ability: AbilityKind::RedFireball,
            direction: Vec2::X,
            has_reflected: false,
            remaining_range_world_units: 16.0,
            remaining_lifetime_seconds: 5.0,
        };
        let mut ranged_transform = Transform::default();
        let geometry = CollisionGeometry::default();
        assert_eq!(
            advance_projectile(&mut ranged, &mut ranged_transform, 1.0, &tuning, &geometry,),
            ProjectileAdvance::Expired
        );
        assert_eq!(ranged_transform.translation.x, 16.0);

        let mut timed = Projectile {
            remaining_range_world_units: 1000.0,
            remaining_lifetime_seconds: 0.1,
            ..ranged
        };
        let mut timed_transform = Transform::default();
        assert_eq!(
            advance_projectile(&mut timed, &mut timed_transform, 0.2, &tuning, &geometry,),
            ProjectileAdvance::Expired
        );
        assert!((timed_transform.translation.x - 25.6).abs() < 0.001);
    }

    #[test]
    fn swept_projectiles_stop_at_the_earliest_solid_contact() {
        let tuning = GameTuning::default();
        let geometry = CollisionGeometry {
            bounds: None,
            solids: vec![
                WorldRect {
                    min: Vec2::new(50.0, -16.0),
                    max: Vec2::new(60.0, 16.0),
                },
                WorldRect {
                    min: Vec2::new(0.0, -16.0),
                    max: Vec2::new(10.0, 16.0),
                },
            ],
            barriers: vec![],
            doors: vec![],
            traversals: vec![],
        };
        let mut projectile = Projectile {
            owner: PlayerId::One,
            ability: AbilityKind::RedFireball,
            direction: Vec2::X,
            has_reflected: false,
            remaining_range_world_units: 1000.0,
            remaining_lifetime_seconds: 5.0,
        };
        let mut transform = Transform::from_xyz(-100.0, 0.0, 0.0);

        assert!(matches!(advance_projectile(
            &mut projectile,
            &mut transform,
            1.0,
            &tuning,
            &geometry,
        ), ProjectileAdvance::Hit(hit) if hit.target == ProjectileHitTarget::Solid(1)));
        assert!((transform.translation.x - (-6.0)).abs() < 0.001);
    }

    #[test]
    fn closed_doors_stop_projectiles_and_open_doors_do_not() {
        let door = DoorGeometry {
            id: StableObjectId::new(LevelId::new(1), 8),
            bounds: WorldRect {
                min: Vec2::new(50.0, -16.0),
                max: Vec2::new(60.0, 16.0),
            },
        };
        let mut geometry = CollisionGeometry {
            bounds: None,
            solids: vec![],
            barriers: vec![],
            doors: vec![door],
            traversals: vec![],
        };
        let hit = first_projectile_hit(
            Vec2::ZERO,
            Vec2::new(100.0, 0.0),
            &geometry,
            Vec2::splat(1.0),
            CharacterKind::Witch,
        )
        .expect("a closed door blocks a projectile");
        assert_eq!(hit.target, ProjectileHitTarget::Solid(0));

        geometry.doors.clear();
        assert!(
            first_projectile_hit(
                Vec2::ZERO,
                Vec2::new(100.0, 0.0),
                &geometry,
                Vec2::splat(1.0),
                CharacterKind::Witch,
            )
            .is_none()
        );
    }

    #[test]
    fn simultaneous_solid_hits_use_geometry_order_for_a_stable_tie() {
        let geometry = CollisionGeometry {
            bounds: None,
            solids: vec![
                WorldRect {
                    min: Vec2::new(0.0, -16.0),
                    max: Vec2::new(10.0, 16.0),
                },
                WorldRect {
                    min: Vec2::new(0.0, -16.0),
                    max: Vec2::new(10.0, 16.0),
                },
            ],
            barriers: vec![],
            doors: vec![],
            traversals: vec![],
        };

        let hit = first_projectile_hit(
            Vec2::new(-20.0, 0.0),
            Vec2::new(100.0, 0.0),
            &geometry,
            Vec2::ZERO,
            CharacterKind::Witch,
        )
        .unwrap();
        assert_eq!(hit.target, ProjectileHitTarget::Solid(0));
        assert!((hit.fraction - 0.2).abs() < 0.001);
        assert_eq!(hit.normal, Vec2::NEG_X);
    }

    #[test]
    fn wrong_character_projectile_cannot_open_an_exclusive_route_barrier() {
        let mut app = ability_collision_test_app();
        let barrier = spawn_test_barrier(&mut app, 1, AbilityKind::BlueFireball, 0.0);
        let bounds = WorldRect {
            min: Vec2::new(0.0, -16.0),
            max: Vec2::new(10.0, 16.0),
        };
        app.world_mut()
            .resource_mut::<CollisionGeometry>()
            .traversals
            .push(TraversalRect {
                allowed_character: CharacterKind::Witch,
                bounds,
            });

        let druid_shot = spawn_test_projectile(&mut app, PlayerId::Two, AbilityKind::BlueFireball);
        advance_collision_test_app(&mut app);

        assert!(app.world().get::<BarrierState>(barrier).is_some());
        assert!(app.world().get::<Projectile>(druid_shot).is_none());

        let witch_shot = spawn_test_projectile(&mut app, PlayerId::One, AbilityKind::BlueFireball);
        advance_collision_test_app(&mut app);

        assert!(app.world().get::<BarrierState>(barrier).is_none());
        assert!(app.world().get::<Projectile>(witch_shot).is_none());
    }

    #[test]
    fn matching_projectile_opens_one_barrier_and_is_consumed() {
        let mut app = ability_collision_test_app();
        let first = spawn_test_barrier(&mut app, 1, AbilityKind::RedFireball, 0.0);
        let second = spawn_test_barrier(&mut app, 2, AbilityKind::BlueFireball, 50.0);
        let projectile = spawn_test_projectile(&mut app, PlayerId::One, AbilityKind::RedFireball);

        advance_collision_test_app(&mut app);

        assert!(app.world().get::<BarrierState>(first).is_none());
        assert!(app.world().get::<BarrierState>(second).is_some());
        assert!(app.world().get::<Projectile>(projectile).is_none());
        assert_eq!(
            app.world().resource::<CollisionGeometry>().barriers.len(),
            1
        );
        assert_eq!(
            app.world().resource::<CollisionGeometry>().barriers[0].id,
            StableObjectId::new(LevelId::new(1), 2)
        );

        let blue_projectile =
            spawn_test_projectile(&mut app, PlayerId::Two, AbilityKind::BlueFireball);
        advance_collision_test_app(&mut app);

        assert!(app.world().get::<BarrierState>(second).is_none());
        assert!(app.world().get::<Projectile>(blue_projectile).is_none());
        assert!(
            app.world()
                .resource::<CollisionGeometry>()
                .barriers
                .is_empty()
        );
    }

    #[test]
    fn red_projectile_destroys_level_001_destructible_stone() {
        let level = LevelDefinition::load_validated(
            "assets/levels/level-001.tmx",
            &["invert_controls", "swap_abilities"],
            &["intro_default"],
        )
        .expect("production level should validate");
        let geometry = level.collision_geometry();
        let target = geometry
            .barriers
            .iter()
            .find(|barrier| barrier.id.object() == 42)
            .expect("level 001 should contain the test stone");
        let start = Vec2::new(
            (target.bounds.min.x + target.bounds.max.x) / 2.0,
            target.bounds.min.y - 16.0,
        );
        let mut app = ability_collision_test_app();
        *app.world_mut().resource_mut::<CollisionGeometry>() = geometry.clone();

        for barrier in &geometry.barriers {
            let render_color = match barrier.color {
                AbilityKind::RedFireball => Color::srgb(0.82, 0.16, 0.14),
                AbilityKind::BlueFireball => Color::srgb(0.18, 0.35, 0.86),
            };
            app.world_mut().spawn((
                LevelOwned,
                BarrierState {
                    id: barrier.id,
                    color: barrier.color,
                },
                Sprite::from_color(render_color, barrier.bounds.max - barrier.bounds.min),
                Transform::from_translation(
                    ((barrier.bounds.min + barrier.bounds.max) / 2.0).extend(1.0),
                ),
            ));
        }

        let red_shot = app
            .world_mut()
            .spawn((
                Projectile {
                    owner: PlayerId::Two,
                    ability: AbilityKind::RedFireball,
                    direction: Vec2::Y,
                    has_reflected: false,
                    remaining_range_world_units: 1000.0,
                    remaining_lifetime_seconds: 5.0,
                },
                Transform::from_translation(start.extend(2.0)),
            ))
            .id();

        advance_collision_test_app(&mut app);

        let expected_remaining = [45, 46, 47]
            .into_iter()
            .collect::<std::collections::BTreeSet<_>>();
        let remaining_entities = app
            .world_mut()
            .query::<&BarrierState>()
            .iter(app.world())
            .map(|barrier| barrier.id.object())
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(remaining_entities, expected_remaining);
        assert!(app.world().get::<Projectile>(red_shot).is_none());
        let mut remaining_ids: Vec<_> = geometry
            .barriers
            .iter()
            .filter_map(|barrier| (barrier.id != target.id).then_some(barrier.id))
            .collect();
        assert_eq!(
            app.world()
                .resource::<CollisionGeometry>()
                .barriers
                .iter()
                .map(|barrier| barrier.id)
                .collect::<Vec<_>>(),
            remaining_ids
        );
        let mut entities = app.world_mut().query::<&BarrierState>();
        let mut rendered_ids: Vec<_> = entities
            .iter(app.world())
            .map(|barrier| barrier.id)
            .collect();
        rendered_ids.sort_unstable();
        remaining_ids.sort_unstable();
        assert_eq!(rendered_ids, remaining_ids);
    }

    #[test]
    fn wrong_color_projectile_reflects_once_and_keeps_barrier_and_collider() {
        let mut app = ability_collision_test_app();
        app.world_mut()
            .resource_mut::<GameTuning>()
            .mana_regeneration_percent_per_second = 0.0;
        let barrier = spawn_test_barrier(&mut app, 1, AbilityKind::RedFireball, 0.0);
        let projectile = spawn_test_projectile(&mut app, PlayerId::One, AbilityKind::BlueFireball);
        let resources = app
            .world_mut()
            .spawn(AbilityResources {
                mana_percent: 90.0,
                cooldown_remaining_seconds: 0.5,
            })
            .id();

        advance_collision_test_app(&mut app);

        assert!(app.world().get::<BarrierState>(barrier).is_some());
        assert!(app.world().get::<Sprite>(barrier).is_some());
        let projectile_state = *app.world().get::<Projectile>(projectile).unwrap();
        assert_eq!(outcomes(&app), [AbilityOutcome::Reflected]);
        assert!(projectile_state.has_reflected);
        assert_eq!(projectile_state.direction, Vec2::NEG_X);
        assert_eq!(
            app.world()
                .get::<Transform>(projectile)
                .unwrap()
                .translation
                .x,
            -7.0
        );
        assert!(projectile_state.remaining_range_world_units < 1000.0);
        assert!(projectile_state.remaining_lifetime_seconds < 5.0);
        assert_eq!(
            app.world()
                .get::<AbilityResources>(resources)
                .unwrap()
                .mana_percent,
            90.0
        );
        assert_eq!(
            app.world().resource::<CollisionGeometry>().barriers.len(),
            1
        );
    }

    #[test]
    fn reflection_uses_the_contact_normal_for_oblique_angles() {
        let reflected = reflect_direction(Vec2::new(0.6, 0.8), Vec2::NEG_X);

        assert!((reflected - Vec2::new(-0.6, 0.8)).length() < 0.001);
        assert!((reflected.length() - 1.0).abs() < 0.001);
    }

    #[test]
    fn reflected_projectile_moves_clear_and_despawns_on_the_next_wall() {
        let mut app = ability_collision_test_app();
        let barrier = spawn_test_barrier(&mut app, 1, AbilityKind::RedFireball, 0.0);
        app.world_mut()
            .resource_mut::<CollisionGeometry>()
            .solids
            .push(WorldRect {
                min: Vec2::new(-500.0, -16.0),
                max: Vec2::new(-480.0, 16.0),
            });
        let projectile = spawn_test_projectile(&mut app, PlayerId::One, AbilityKind::BlueFireball);

        advance_collision_test_app(&mut app);
        assert_eq!(
            app.world()
                .get::<Transform>(projectile)
                .unwrap()
                .translation
                .x,
            -7.0
        );
        let first_bounce = *app.world().get::<Projectile>(projectile).unwrap();
        assert!(first_bounce.has_reflected);

        advance_collision_test_app(&mut app);
        assert!(app.world().get::<Projectile>(projectile).is_some());
        assert_eq!(
            app.world()
                .get::<Transform>(projectile)
                .unwrap()
                .translation
                .x,
            -263.0
        );

        advance_collision_test_app(&mut app);
        assert!(app.world().get::<Projectile>(projectile).is_none());
        assert!(app.world().get::<BarrierState>(barrier).is_some());
        assert_eq!(
            app.world().resource::<CollisionGeometry>().barriers.len(),
            1
        );
    }

    #[test]
    fn simultaneous_matching_hits_destroy_barrier_once_without_stale_collision() {
        let mut app = ability_collision_test_app();
        let barrier = spawn_test_barrier(&mut app, 1, AbilityKind::RedFireball, 0.0);
        let first = spawn_test_projectile(&mut app, PlayerId::One, AbilityKind::RedFireball);
        let second = spawn_test_projectile(&mut app, PlayerId::Two, AbilityKind::RedFireball);

        advance_collision_test_app(&mut app);

        assert!(app.world().get::<BarrierState>(barrier).is_none());
        assert!(app.world().get::<Sprite>(barrier).is_none());
        assert!(app.world().get::<Projectile>(first).is_none());
        assert!(app.world().get::<Projectile>(second).is_none());
        assert_eq!(outcomes(&app), [AbilityOutcome::BarrierDestroyed]);
        assert!(
            app.world()
                .resource::<CollisionGeometry>()
                .barriers
                .is_empty()
        );
        app.update();
        assert!(
            app.world()
                .resource::<CollisionGeometry>()
                .barriers
                .is_empty()
        );
    }

    #[test]
    fn partner_body_does_not_block_projectile_motion() {
        let tuning = GameTuning::default();
        let mut app = App::new();
        app.add_plugins(StatesPlugin)
            .add_plugins(GameFlowPlugin)
            .insert_resource(tuning)
            .insert_resource(CollisionGeometry::default())
            .insert_resource(Time::<Virtual>::default())
            .add_plugins(AbilityPlugin);
        let partner = app
            .world_mut()
            .spawn((
                PlayerIdentity::for_player(PlayerId::Two),
                PlayerBody {
                    half_extents: Vec2::splat(16.0),
                },
                Transform::default(),
            ))
            .id();
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Loading);
        app.update();
        let projectile = app
            .world_mut()
            .spawn((
                Projectile {
                    owner: PlayerId::One,
                    ability: AbilityKind::RedFireball,
                    direction: Vec2::X,
                    has_reflected: false,
                    remaining_range_world_units: 1000.0,
                    remaining_lifetime_seconds: 5.0,
                },
                Transform::from_xyz(-100.0, 0.0, 1.0),
            ))
            .id();
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Playing);
        app.update();
        app.world_mut()
            .resource_mut::<Time<Virtual>>()
            .advance_by(Duration::from_secs(1));
        app.update();

        assert!(app.world().get::<Projectile>(projectile).is_some());
        assert_eq!(
            app.world()
                .get::<Transform>(projectile)
                .unwrap()
                .translation
                .x,
            156.0
        );
        assert_eq!(
            app.world().get::<Transform>(partner).unwrap().translation,
            Vec3::ZERO
        );
    }

    #[test]
    fn projectiles_stop_at_world_bounds() {
        let tuning = GameTuning::default();
        let geometry = CollisionGeometry {
            bounds: Some(WorldRect {
                min: Vec2::splat(-32.0),
                max: Vec2::splat(32.0),
            }),
            solids: vec![],
            barriers: vec![],
            doors: vec![],
            traversals: vec![],
        };
        let mut projectile = Projectile {
            owner: PlayerId::One,
            ability: AbilityKind::RedFireball,
            direction: Vec2::X,
            has_reflected: false,
            remaining_range_world_units: 1000.0,
            remaining_lifetime_seconds: 5.0,
        };
        let mut transform = Transform::from_xyz(0.0, 0.0, 0.0);

        assert!(matches!(advance_projectile(
            &mut projectile,
            &mut transform,
            1.0,
            &tuning,
            &geometry,
        ), ProjectileAdvance::Hit(hit) if hit.target == ProjectileHitTarget::Bounds));
        assert!((transform.translation.x - 26.0).abs() < 0.001);
    }

    #[test]
    fn completing_a_level_clears_projectiles() {
        let mut app = App::new();
        app.add_plugins(StatesPlugin)
            .add_plugins(GameFlowPlugin)
            .insert_resource(GameTuning::default())
            .insert_resource(CollisionGeometry::default())
            .insert_resource(Time::<Virtual>::default())
            .add_plugins(AbilityPlugin);
        app.world_mut().spawn(Projectile {
            owner: PlayerId::One,
            ability: AbilityKind::RedFireball,
            direction: Vec2::Y,
            has_reflected: false,
            remaining_range_world_units: 64.0,
            remaining_lifetime_seconds: 1.0,
        });
        for state in [GameState::Loading, GameState::Playing, GameState::Complete] {
            app.world_mut()
                .resource_mut::<NextState<GameState>>()
                .set(state);
            app.update();
        }

        let mut projectiles = app.world_mut().query::<&Projectile>();
        assert_eq!(projectiles.iter(app.world()).count(), 0);
    }

    #[test]
    fn loading_a_level_clears_projectiles() {
        let mut app = App::new();
        app.add_plugins(StatesPlugin)
            .add_plugins(GameFlowPlugin)
            .insert_resource(GameTuning::default())
            .insert_resource(CollisionGeometry::default())
            .insert_resource(Time::<Virtual>::default())
            .add_plugins(AbilityPlugin);
        app.world_mut().spawn(Projectile {
            owner: PlayerId::One,
            ability: AbilityKind::RedFireball,
            direction: Vec2::Y,
            has_reflected: false,
            remaining_range_world_units: 64.0,
            remaining_lifetime_seconds: 1.0,
        });
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Loading);
        app.update();

        let mut projectiles = app.world_mut().query::<&Projectile>();
        assert_eq!(projectiles.iter(app.world()).count(), 0);
    }

    #[test]
    fn resource_timers_use_virtual_time_and_freeze_when_it_is_paused() {
        let tuning = GameTuning::default();
        let mut app = App::new();
        app.add_plugins(StatesPlugin)
            .add_plugins(GameFlowPlugin)
            .insert_resource(tuning)
            .insert_resource(CollisionGeometry::default())
            .insert_resource(Time::<Virtual>::default())
            .add_plugins(AbilityPlugin);
        let player = app
            .world_mut()
            .spawn(AbilityResources {
                mana_percent: 50.0,
                cooldown_remaining_seconds: 0.5,
            })
            .id();

        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Loading);
        app.update();
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Playing);
        app.update();
        app.world_mut()
            .resource_mut::<Time<Virtual>>()
            .advance_by(Duration::from_millis(200));
        app.update();
        assert_eq!(
            app.world().get::<AbilityResources>(player),
            Some(&AbilityResources {
                mana_percent: 50.6,
                cooldown_remaining_seconds: 0.3,
            })
        );

        app.world_mut().resource_mut::<Time<Virtual>>().pause();
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Paused);
        app.update();
        assert_eq!(
            app.world().resource::<State<GameState>>().get(),
            &GameState::Paused
        );
        app.world_mut()
            .resource_mut::<Time<Virtual>>()
            .advance_by(Duration::from_secs(1));
        app.update();
        assert_eq!(
            app.world().get::<AbilityResources>(player),
            Some(&AbilityResources {
                mana_percent: 50.6,
                cooldown_remaining_seconds: 0.3,
            })
        );
    }

    #[test]
    fn exchanging_slots_keeps_each_players_resources() {
        let tuning = GameTuning::default();
        let witch_identity = PlayerIdentity::for_player(PlayerId::One);
        let druid_identity = PlayerIdentity::for_player(PlayerId::Two);
        let mut witch_slots = AbilitySlots::starting_for(CharacterKind::Witch);
        let mut druid_slots = AbilitySlots::starting_for(CharacterKind::Druid);
        let mut witch_resources = AbilityResources::full(&tuning);
        let druid_resources = AbilityResources::full(&tuning);
        assert!(witch_resources.try_cast(&tuning));
        let witch_resources_before_swap = witch_resources;
        let druid_resources_before_swap = druid_resources;

        std::mem::swap(&mut witch_slots, &mut druid_slots);

        assert_eq!(witch_identity.character(), CharacterKind::Witch);
        assert_eq!(druid_identity.character(), CharacterKind::Druid);
        assert_eq!(
            witch_slots.get(AbilitySlot::One),
            Some(AbilityKind::BlueFireball)
        );
        assert_eq!(
            druid_slots.get(AbilitySlot::One),
            Some(AbilityKind::RedFireball)
        );
        assert_eq!(witch_resources, witch_resources_before_swap);
        assert_eq!(druid_resources, druid_resources_before_swap);
    }
}
