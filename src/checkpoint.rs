use std::collections::{BTreeMap, BTreeSet, HashSet};

use bevy::{ecs::system::SystemParam, prelude::*};

use crate::{
    doors::{RuntimeButton, RuntimeDoor},
    features::{FeatureApplied, PendingFeatureRequests},
    model::{GameTuning, PlayerId, PlayerIdentity, StableObjectId},
    state::{GameState, GameplaySet},
    world::level::{
        CollisionGeometry, DoorGeometry, FeatureId, LevelDefinition, LevelObject, WorldRect,
    },
};

pub const INITIAL_CHECKPOINT_CHARGES: u8 = 3;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum CheckpointId {
    Start,
    Authored(StableObjectId),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CheckpointActivationState {
    Available,
    PendingFeature,
    Activated,
}

#[derive(Component, Clone, Debug, PartialEq)]
pub struct AuthoredCheckpoint {
    pub id: StableObjectId,
    pub feature_id: FeatureId,
    pub bounds: WorldRect,
}

#[derive(Resource, Clone, Debug, Eq, PartialEq)]
pub struct CheckpointRuntime {
    current: CheckpointId,
    charges_remaining: u8,
    authored: BTreeMap<StableObjectId, CheckpointActivationState>,
    post_feature_snapshot_pending: bool,
}

impl Default for CheckpointRuntime {
    fn default() -> Self {
        Self {
            current: CheckpointId::Start,
            charges_remaining: INITIAL_CHECKPOINT_CHARGES,
            authored: BTreeMap::new(),
            post_feature_snapshot_pending: false,
        }
    }
}

impl CheckpointRuntime {
    pub fn reset(&mut self, definition: &LevelDefinition) {
        self.current = CheckpointId::Start;
        self.charges_remaining = INITIAL_CHECKPOINT_CHARGES;
        self.authored = definition
            .objects
            .iter()
            .filter_map(|object| match object {
                LevelObject::Checkpoint { id, .. } => {
                    Some((*id, CheckpointActivationState::Available))
                }
                _ => None,
            })
            .collect();
        self.post_feature_snapshot_pending = false;
    }

    pub fn current(&self) -> CheckpointId {
        self.current
    }

    pub fn charges_remaining(&self) -> u8 {
        self.charges_remaining
    }

    pub fn activation_state(&self, id: StableObjectId) -> Option<CheckpointActivationState> {
        self.authored.get(&id).copied()
    }

    pub fn begin_activation(&mut self, id: StableObjectId) -> bool {
        let Some(state) = self.authored.get_mut(&id) else {
            return false;
        };
        if *state != CheckpointActivationState::Available {
            return false;
        }
        *state = CheckpointActivationState::PendingFeature;
        true
    }

    pub fn apply_feature(&mut self, id: StableObjectId) -> bool {
        let Some(state) = self.authored.get_mut(&id) else {
            return false;
        };
        if *state != CheckpointActivationState::PendingFeature {
            return false;
        }
        *state = CheckpointActivationState::Activated;
        self.current = CheckpointId::Authored(id);
        self.post_feature_snapshot_pending = true;
        true
    }

    pub fn cancel_activation(&mut self, id: StableObjectId) -> bool {
        let Some(state) = self.authored.get_mut(&id) else {
            return false;
        };
        if *state != CheckpointActivationState::PendingFeature {
            return false;
        }
        *state = CheckpointActivationState::Available;
        true
    }

    pub fn finalize_pending_activations(&mut self, applied: &BTreeSet<StableObjectId>) {
        let pending: Vec<_> = self
            .authored
            .iter()
            .filter_map(|(id, state)| {
                (*state == CheckpointActivationState::PendingFeature).then_some(*id)
            })
            .collect();
        for id in pending {
            if applied.contains(&id) {
                self.apply_feature(id);
            } else {
                self.cancel_activation(id);
            }
        }
    }

    pub fn post_feature_snapshot_pending(&self) -> bool {
        self.post_feature_snapshot_pending
    }

    pub fn mark_snapshot_captured(&mut self) {
        self.post_feature_snapshot_pending = false;
    }
}

pub struct CheckpointPlugin;

impl Plugin for CheckpointPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CheckpointRuntime>()
            .init_resource::<PendingFeatureRequests>()
            .init_resource::<InteractionContacts>()
            .add_systems(OnEnter(GameState::Loading), clear_interaction_contacts)
            .add_systems(
                Update,
                trigger_nearby_interactables
                    .in_set(GameplaySet::InteractionsAndTriggerCollection)
                    .run_if(in_state(GameState::Playing)),
            )
            .add_systems(
                Update,
                finalize_checkpoint_activations
                    .after(crate::features::FeatureTransactionSet::Apply)
                    .in_set(GameplaySet::FeatureApplication)
                    .run_if(in_state(GameState::Playing)),
            );
    }
}

type RuntimeDoorSprites<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut RuntimeDoor,
        &'static mut Sprite,
        &'static mut Visibility,
    ),
    (With<RuntimeDoor>, Without<RuntimeButton>),
>;
type RuntimeButtonSprites<'w, 's> = Query<
    'w,
    's,
    (&'static mut RuntimeButton, &'static mut Sprite),
    (With<RuntimeButton>, Without<RuntimeDoor>),
>;

/// Interactables each player was within range of on the previous tick, so a
/// trigger fires once on entry instead of every tick while a player stands there.
#[derive(Resource, Default)]
struct InteractionContacts([BTreeSet<StableObjectId>; 2]);

fn clear_interaction_contacts(mut contacts: ResMut<InteractionContacts>) {
    *contacts = InteractionContacts::default();
}

#[derive(SystemParam)]
struct InteractionParams<'w, 's> {
    tuning: Res<'w, GameTuning>,
    players: Query<'w, 's, (&'static PlayerIdentity, &'static Transform)>,
    checkpoints: Query<'w, 's, &'static AuthoredCheckpoint>,
    runtime: ResMut<'w, CheckpointRuntime>,
    contacts: ResMut<'w, InteractionContacts>,
    requests: ResMut<'w, PendingFeatureRequests>,
    geometry: ResMut<'w, CollisionGeometry>,
    doors: RuntimeDoorSprites<'w, 's>,
    buttons: RuntimeButtonSprites<'w, 's>,
}

fn trigger_nearby_interactables(mut params: InteractionParams) {
    let interaction_range =
        params.tuning.interaction_range_tiles * params.tuning.tile_size_world_units;
    let max_distance_squared = interaction_range * interaction_range;
    let button_data: Vec<_> = params
        .buttons
        .iter_mut()
        .map(|(button, _)| (button.id, button.door_id, button.bounds))
        .collect();
    let mut toggled_doors = HashSet::new();
    for player in PlayerId::ALL {
        let slot = match player {
            PlayerId::One => 0,
            PlayerId::Two => 1,
        };
        let Some(position) = params.players.iter().find_map(|(identity, transform)| {
            (identity.player_id() == player).then_some(transform.translation.truncate())
        }) else {
            params.contacts.0[slot].clear();
            continue;
        };
        let mut in_range: Vec<_> = params
            .checkpoints
            .iter()
            .filter_map(|checkpoint| {
                (squared_distance_to_bounds(position, checkpoint.bounds) <= max_distance_squared)
                    .then_some((
                        checkpoint.id,
                        InteractionTarget::Checkpoint {
                            id: checkpoint.id,
                            feature_id: checkpoint.feature_id.clone(),
                            bounds: checkpoint.bounds,
                        },
                    ))
            })
            .collect();
        in_range.extend(button_data.iter().filter_map(|(id, door_id, bounds)| {
            (squared_distance_to_bounds(position, *bounds) <= max_distance_squared)
                .then_some((*id, InteractionTarget::Button { door_id: *door_id }))
        }));
        in_range.sort_by_key(|(id, _)| *id);
        let current: BTreeSet<_> = in_range.iter().map(|(id, _)| *id).collect();
        let previous = std::mem::replace(&mut params.contacts.0[slot], current);
        for (_, target) in in_range
            .into_iter()
            .filter(|(id, _)| !previous.contains(id))
        {
            match target {
                InteractionTarget::Checkpoint {
                    id,
                    feature_id,
                    bounds,
                } if params.runtime.begin_activation(id) => {
                    params
                        .requests
                        .enqueue_at(id, feature_id, (bounds.min + bounds.max) / 2.0);
                }
                InteractionTarget::Button { door_id } if toggled_doors.insert(door_id) => {
                    let mut changed_door = None;
                    for (mut door, mut sprite, mut visibility) in &mut params.doors {
                        if door.id != door_id {
                            continue;
                        }
                        door.is_open = !door.is_open;
                        *visibility = if door.is_open {
                            Visibility::Hidden
                        } else {
                            sprite.image = door.closed_image.clone();
                            Visibility::Visible
                        };
                        changed_door = Some((door.is_open, door.bounds));
                        break;
                    }
                    let Some((is_open, bounds)) = changed_door else {
                        continue;
                    };
                    params.geometry.doors.retain(|door| door.id != door_id);
                    if !is_open {
                        params.geometry.doors.push(DoorGeometry {
                            id: door_id,
                            bounds,
                        });
                        params.geometry.doors.sort_by_key(|door| door.id);
                    }
                    for (mut button, mut sprite) in &mut params.buttons {
                        if button.door_id == door_id {
                            button.is_pressed = is_open;
                            sprite.image = if is_open {
                                button.pressed_image.clone()
                            } else {
                                button.unpressed_image.clone()
                            };
                        }
                    }
                }
                InteractionTarget::Checkpoint { .. } | InteractionTarget::Button { .. } => {}
            }
        }
    }
}

enum InteractionTarget {
    Checkpoint {
        id: StableObjectId,
        feature_id: FeatureId,
        bounds: WorldRect,
    },
    Button {
        door_id: StableObjectId,
    },
}

fn squared_distance_to_bounds(position: Vec2, bounds: WorldRect) -> f32 {
    let closest = position.clamp(bounds.min, bounds.max);
    position.distance_squared(closest)
}

fn finalize_checkpoint_activations(
    mut applied: MessageReader<FeatureApplied>,
    mut runtime: ResMut<CheckpointRuntime>,
) {
    let applied_ids: BTreeSet<_> = applied
        .read()
        .map(|notification| notification.trigger_id)
        .collect();
    runtime.finalize_pending_activations(&applied_ids);
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use bevy::prelude::*;

    use super::{
        AuthoredCheckpoint, CheckpointActivationState, CheckpointId, CheckpointRuntime,
        INITIAL_CHECKPOINT_CHARGES, InteractionContacts, finalize_checkpoint_activations,
        trigger_nearby_interactables,
    };
    use crate::features::{FeatureApplied, PendingFeatureRequests, apply_feature_transactions};
    use crate::input::{InputGate, InputMappings, MappedMovementIntent, SemanticActionBuffer};
    use crate::{
        doors::{RuntimeButton, RuntimeDoor},
        model::{
            AbilityKind, AbilitySlot, AbilitySlots, GameTuning, LevelId, PlayerId, PlayerIdentity,
            StableObjectId,
        },
        world::{
            level::{CollisionGeometry, FeatureId, LevelDefinition, LevelObject, WorldRect},
            lifecycle::LevelLifecycleConfig,
        },
    };

    #[derive(Resource, Default)]
    struct AppliedFeatures(Vec<FeatureApplied>);

    /// Far from every fixture object so spawning never triggers an interactable.
    const PARKED_POSITION: Vec2 = Vec2::new(-100_000.0, -100_000.0);

    fn collect_applied_features(
        mut reader: MessageReader<FeatureApplied>,
        mut applied: ResMut<AppliedFeatures>,
    ) {
        applied.0.extend(reader.read().cloned());
    }

    fn definition_with_checkpoints() -> LevelDefinition {
        LevelDefinition::load("assets/fixtures/level-schema.tmx")
            .expect("schema fixture should parse")
    }

    fn checkpoint_test_app() -> (App, BTreeMap<u32, (Vec2, WorldRect)>) {
        let definition = definition_with_checkpoints();
        let mut runtime = CheckpointRuntime::default();
        runtime.reset(&definition);
        let checkpoints: BTreeMap<_, _> = definition
            .objects
            .iter()
            .filter_map(|object| match object {
                LevelObject::Checkpoint { id, bounds, .. } => {
                    let center = (bounds.min + bounds.max) / 2.0;
                    Some((id.object(), (center, *bounds)))
                }
                _ => None,
            })
            .collect();
        let mut app = App::new();
        app.insert_resource(LevelLifecycleConfig::default())
            .insert_resource(GameTuning::default())
            .insert_resource(definition.collision_geometry())
            .insert_resource(runtime)
            .init_resource::<PendingFeatureRequests>()
            .init_resource::<InputMappings>()
            .init_resource::<MappedMovementIntent>()
            .init_resource::<InputGate>()
            .init_resource::<SemanticActionBuffer>()
            .init_resource::<InteractionContacts>()
            .init_resource::<AppliedFeatures>()
            .add_message::<FeatureApplied>()
            .add_systems(
                Update,
                (
                    trigger_nearby_interactables,
                    apply_feature_transactions,
                    collect_applied_features,
                    finalize_checkpoint_activations,
                )
                    .chain(),
            );
        for object in &definition.objects {
            if let LevelObject::Checkpoint {
                id,
                feature_id,
                bounds,
            } = object
            {
                app.world_mut().spawn(AuthoredCheckpoint {
                    id: *id,
                    feature_id: feature_id.clone(),
                    bounds: *bounds,
                });
            }
        }
        for player in PlayerId::ALL {
            app.world_mut().spawn((
                PlayerIdentity::for_player(player),
                AbilitySlots::starting_for(player.character()),
                Transform::from_translation(PARKED_POSITION.extend(0.0)),
            ));
        }
        (app, checkpoints)
    }

    fn door_interaction_test_app() -> App {
        let definition = LevelDefinition::load_validated(
            "assets/fixtures/doors.tmx",
            &["invert_controls", "swap_abilities"],
            &["intro_default"],
        )
        .expect("door fixture should validate");
        let mut runtime = CheckpointRuntime::default();
        runtime.reset(&definition);
        let mut image_assets = Assets::<Image>::default();
        let closed_door_image = image_assets.add(Image::default());
        let button_unpressed_image = image_assets.add(Image::default());
        let button_pressed_image = image_assets.add(Image::default());
        let mut app = App::new();
        app.insert_resource(GameTuning::default())
            .insert_resource(image_assets)
            .insert_resource(runtime)
            .insert_resource(definition.collision_geometry())
            .init_resource::<PendingFeatureRequests>()
            .init_resource::<InteractionContacts>()
            .add_systems(Update, trigger_nearby_interactables);
        for object in &definition.objects {
            match object {
                LevelObject::Door { id, bounds, .. } => {
                    let center = (bounds.min + bounds.max) / 2.0;
                    app.world_mut().spawn((
                        RuntimeDoor {
                            id: *id,
                            bounds: *bounds,
                            is_open: false,
                            closed_image: closed_door_image.clone(),
                        },
                        Sprite::from_image(closed_door_image.clone()),
                        Transform::from_translation(center.extend(1.0)),
                        Visibility::Visible,
                    ));
                }
                LevelObject::Button {
                    id,
                    door_id,
                    bounds,
                } => {
                    let center = (bounds.min + bounds.max) / 2.0;
                    app.world_mut().spawn((
                        RuntimeButton {
                            id: *id,
                            door_id: *door_id,
                            bounds: *bounds,
                            is_pressed: false,
                            unpressed_image: button_unpressed_image.clone(),
                            pressed_image: button_pressed_image.clone(),
                        },
                        Sprite::from_image(button_unpressed_image.clone()),
                        Transform::from_translation(center.extend(1.0)),
                    ));
                }
                _ => {}
            }
        }
        for player in PlayerId::ALL {
            app.world_mut().spawn((
                PlayerIdentity::for_player(player),
                Transform::from_translation(PARKED_POSITION.extend(0.0)),
            ));
        }
        app
    }

    fn player_entity(app: &mut App, player: PlayerId) -> Entity {
        let world = app.world_mut();
        world
            .query::<(Entity, &PlayerIdentity)>()
            .iter(world)
            .find_map(|(entity, identity)| (identity.player_id() == player).then_some(entity))
            .expect("player should be spawned")
    }

    fn door_entity(app: &mut App, id: StableObjectId) -> Entity {
        let world = app.world_mut();
        world
            .query::<(Entity, &RuntimeDoor)>()
            .iter(world)
            .find_map(|(entity, door)| (door.id == id).then_some(entity))
            .expect("door should be spawned")
    }

    fn button_entities(app: &mut App, door_id: StableObjectId) -> Vec<Entity> {
        let world = app.world_mut();
        world
            .query::<(Entity, &RuntimeButton)>()
            .iter(world)
            .filter_map(|(entity, button)| (button.door_id == door_id).then_some(entity))
            .collect()
    }

    fn button_center(app: &mut App, id: StableObjectId) -> Vec2 {
        let world = app.world_mut();
        let entity = world
            .query::<(Entity, &RuntimeButton)>()
            .iter(world)
            .find_map(|(entity, button)| (button.id == id).then_some(entity))
            .expect("button should be spawned");
        let button = world.get::<RuntimeButton>(entity).unwrap();
        (button.bounds.min + button.bounds.max) / 2.0
    }

    fn set_player_position(app: &mut App, player: PlayerId, position: Vec2) {
        let entity = player_entity(app, player);
        app.world_mut()
            .get_mut::<Transform>(entity)
            .unwrap()
            .translation = position.extend(0.0);
    }

    #[test]
    fn start_checkpoint_is_implicit_and_starts_with_three_charges() {
        let runtime = CheckpointRuntime::default();

        assert_eq!(runtime.current(), CheckpointId::Start);
        assert_eq!(runtime.charges_remaining(), INITIAL_CHECKPOINT_CHARGES);
        assert!(!runtime.post_feature_snapshot_pending());
    }

    #[test]
    fn level_reset_loads_each_authored_checkpoint_as_distinct_and_available() {
        let definition = definition_with_checkpoints();
        let first = StableObjectId::new(LevelId::new(7), 6);
        let second = StableObjectId::new(LevelId::new(7), 12);
        let mut runtime = CheckpointRuntime::default();

        runtime.reset(&definition);

        assert_eq!(runtime.current(), CheckpointId::Start);
        assert_eq!(runtime.charges_remaining(), INITIAL_CHECKPOINT_CHARGES);
        assert_eq!(
            runtime.activation_state(first),
            Some(CheckpointActivationState::Available)
        );
        assert_eq!(
            runtime.activation_state(second),
            Some(CheckpointActivationState::Available)
        );
        assert_ne!(first, second);
        assert!(!runtime.post_feature_snapshot_pending());
    }

    #[test]
    fn current_changes_only_after_feature_and_reserves_post_feature_snapshot() {
        let definition = definition_with_checkpoints();
        let id = StableObjectId::new(LevelId::new(7), 6);
        let mut runtime = CheckpointRuntime::default();
        runtime.reset(&definition);

        assert!(runtime.begin_activation(id));
        assert_eq!(runtime.current(), CheckpointId::Start);
        assert_eq!(
            runtime.activation_state(id),
            Some(CheckpointActivationState::PendingFeature)
        );
        assert!(runtime.apply_feature(id));
        assert_eq!(runtime.current(), CheckpointId::Authored(id));
        assert_eq!(runtime.charges_remaining(), INITIAL_CHECKPOINT_CHARGES);
        assert_eq!(
            runtime.activation_state(id),
            Some(CheckpointActivationState::Activated)
        );
        assert!(runtime.post_feature_snapshot_pending());

        runtime.mark_snapshot_captured();

        assert!(!runtime.post_feature_snapshot_pending());
    }

    #[test]
    fn a_checkpoint_cannot_be_activated_twice() {
        let definition = definition_with_checkpoints();
        let id = StableObjectId::new(LevelId::new(7), 6);
        let mut runtime = CheckpointRuntime::default();
        runtime.reset(&definition);

        assert!(runtime.begin_activation(id));
        assert!(runtime.apply_feature(id));
        assert!(!runtime.begin_activation(id));
        assert!(!runtime.apply_feature(id));
    }

    #[test]
    fn authored_checkpoint_component_keeps_stable_identity_and_feature() {
        let id = StableObjectId::new(LevelId::new(4), 12);
        let checkpoint = AuthoredCheckpoint {
            id,
            feature_id: FeatureId::new("swap_abilities"),
            bounds: WorldRect {
                min: Vec2::ZERO,
                max: Vec2::splat(32.0),
            },
        };

        assert_eq!(checkpoint.id, id);
        assert_eq!(checkpoint.feature_id.as_str(), "swap_abilities");
        assert_eq!(
            checkpoint.bounds.max - checkpoint.bounds.min,
            Vec2::splat(32.0)
        );
    }

    #[test]
    fn entering_a_checkpoints_range_activates_it_without_any_button() {
        let (mut app, checkpoints) = checkpoint_test_app();
        let first = StableObjectId::new(LevelId::new(7), 6);
        set_player_position(&mut app, PlayerId::One, checkpoints[&6].0);

        app.update();

        let runtime = app.world().resource::<CheckpointRuntime>();
        assert_eq!(runtime.current(), CheckpointId::Authored(first));
        assert_eq!(
            runtime.activation_state(first),
            Some(CheckpointActivationState::Activated)
        );
        assert_eq!(
            app.world().resource::<AppliedFeatures>().0[0].world_origin,
            checkpoints[&6].0
        );
    }

    #[test]
    fn staying_parked_away_from_checkpoints_does_nothing() {
        let (mut app, _) = checkpoint_test_app();
        let first = StableObjectId::new(LevelId::new(7), 6);

        app.update();

        let runtime = app.world().resource::<CheckpointRuntime>();
        assert_eq!(runtime.current(), CheckpointId::Start);
        assert_eq!(
            runtime.activation_state(first),
            Some(CheckpointActivationState::Available)
        );
    }

    #[test]
    fn a_checkpoint_outside_the_configured_range_does_not_activate() {
        let (mut app, checkpoints) = checkpoint_test_app();
        let first = StableObjectId::new(LevelId::new(7), 6);
        set_player_position(
            &mut app,
            PlayerId::One,
            checkpoints[&6].0 + Vec2::splat(256.0),
        );

        app.update();

        let runtime = app.world().resource::<CheckpointRuntime>();
        assert_eq!(runtime.current(), CheckpointId::Start);
        assert_eq!(
            runtime.activation_state(first),
            Some(CheckpointActivationState::Available)
        );
    }

    #[test]
    fn a_cancelled_activation_is_not_retried_while_the_player_stays_in_range() {
        let (mut app, checkpoints) = checkpoint_test_app();
        let first = StableObjectId::new(LevelId::new(7), 6);
        let druid = player_entity(&mut app, PlayerId::Two);
        app.world_mut().despawn(druid);
        set_player_position(&mut app, PlayerId::One, checkpoints[&6].0);
        app.update();
        app.world_mut().spawn((
            PlayerIdentity::for_player(PlayerId::Two),
            AbilitySlots::starting_for(PlayerId::Two.character()),
            Transform::from_translation(PARKED_POSITION.extend(0.0)),
        ));

        app.update();

        assert_eq!(
            app.world()
                .resource::<CheckpointRuntime>()
                .activation_state(first),
            Some(CheckpointActivationState::Available)
        );
    }

    #[test]
    fn simultaneous_entries_activate_a_checkpoint_once() {
        let (mut app, checkpoints) = checkpoint_test_app();
        let first = StableObjectId::new(LevelId::new(7), 6);
        for player in PlayerId::ALL {
            set_player_position(&mut app, player, checkpoints[&6].0);
        }

        app.update();

        let runtime = app.world().resource::<CheckpointRuntime>();
        assert_eq!(runtime.current(), CheckpointId::Authored(first));
        assert_eq!(
            runtime.activation_state(first),
            Some(CheckpointActivationState::Activated)
        );
        let witch = player_entity(&mut app, PlayerId::One);
        let druid = player_entity(&mut app, PlayerId::Two);
        let witch_slots = *app.world().get::<AbilitySlots>(witch).unwrap();
        let druid_slots = *app.world().get::<AbilitySlots>(druid).unwrap();
        assert_eq!(
            witch_slots.get(AbilitySlot::One),
            Some(AbilityKind::BlueFireball)
        );
        assert_eq!(
            druid_slots.get(AbilitySlot::One),
            Some(AbilityKind::RedFireball)
        );
    }

    #[test]
    fn activated_checkpoint_cannot_replace_a_later_checkpoint() {
        let (mut app, checkpoints) = checkpoint_test_app();
        let first = StableObjectId::new(LevelId::new(7), 6);
        let second = StableObjectId::new(LevelId::new(7), 12);
        set_player_position(&mut app, PlayerId::One, checkpoints[&6].0);
        app.update();

        set_player_position(&mut app, PlayerId::One, checkpoints[&12].0);
        app.update();
        assert_eq!(
            app.world().resource::<CheckpointRuntime>().current(),
            CheckpointId::Authored(second)
        );

        set_player_position(&mut app, PlayerId::One, checkpoints[&6].0);
        app.update();

        let runtime = app.world().resource::<CheckpointRuntime>();
        assert_eq!(runtime.current(), CheckpointId::Authored(second));
        assert_eq!(
            runtime.activation_state(first),
            Some(CheckpointActivationState::Activated)
        );
    }

    #[test]
    fn failed_feature_application_cancels_the_checkpoint_activation() {
        let (mut app, checkpoints) = checkpoint_test_app();
        let first = StableObjectId::new(LevelId::new(7), 6);
        let druid = player_entity(&mut app, PlayerId::Two);
        app.world_mut().despawn(druid);
        set_player_position(&mut app, PlayerId::One, checkpoints[&6].0);

        app.update();

        let runtime = app.world().resource::<CheckpointRuntime>();
        assert_eq!(runtime.current(), CheckpointId::Start);
        assert_eq!(
            runtime.activation_state(first),
            Some(CheckpointActivationState::Available)
        );
    }

    #[test]
    fn either_player_toggles_a_door_once_and_syncs_all_linked_buttons() {
        let mut app = door_interaction_test_app();
        let red_door = StableObjectId::new(LevelId::new(88), 7);
        let red_buttons = button_entities(&mut app, red_door);
        assert_eq!(red_buttons.len(), 2);
        let first_button = StableObjectId::new(LevelId::new(88), 9);
        let position = button_center(&mut app, first_button);
        set_player_position(&mut app, PlayerId::One, position);
        set_player_position(&mut app, PlayerId::Two, position);
        app.update();

        let door = door_entity(&mut app, red_door);
        assert!(app.world().get::<RuntimeDoor>(door).unwrap().is_open);
        assert_eq!(
            *app.world().get::<Visibility>(door).unwrap(),
            Visibility::Hidden
        );
        assert!(
            !app.world()
                .resource::<CollisionGeometry>()
                .doors
                .iter()
                .any(|door| door.id == red_door)
        );
        assert!(red_buttons.iter().all(|entity| {
            let button = app.world().get::<RuntimeButton>(*entity).unwrap();
            let sprite = app.world().get::<Sprite>(*entity).unwrap();
            button.is_pressed && sprite.image.id() == button.pressed_image.id()
        }));

        let second_button = StableObjectId::new(LevelId::new(88), 10);
        let position = button_center(&mut app, second_button);
        set_player_position(&mut app, PlayerId::Two, position);
        app.update();

        assert!(!app.world().get::<RuntimeDoor>(door).unwrap().is_open);
        assert_eq!(
            *app.world().get::<Visibility>(door).unwrap(),
            Visibility::Visible
        );
        assert!(
            app.world()
                .resource::<CollisionGeometry>()
                .doors
                .iter()
                .any(|door| door.id == red_door)
        );
        assert!(red_buttons.iter().all(|entity| {
            let button = app.world().get::<RuntimeButton>(*entity).unwrap();
            let sprite = app.world().get::<Sprite>(*entity).unwrap();
            !button.is_pressed && sprite.image.id() == button.unpressed_image.id()
        }));
    }

    #[test]
    fn a_door_button_toggles_once_per_entry_not_every_tick() {
        let mut app = door_interaction_test_app();
        let red_door = StableObjectId::new(LevelId::new(88), 7);
        let button = StableObjectId::new(LevelId::new(88), 9);
        let position = button_center(&mut app, button);
        let door = door_entity(&mut app, red_door);

        set_player_position(&mut app, PlayerId::One, position);
        app.update();
        assert!(app.world().get::<RuntimeDoor>(door).unwrap().is_open);

        app.update();
        app.update();
        assert!(app.world().get::<RuntimeDoor>(door).unwrap().is_open);

        set_player_position(&mut app, PlayerId::One, PARKED_POSITION);
        app.update();
        assert!(app.world().get::<RuntimeDoor>(door).unwrap().is_open);

        set_player_position(&mut app, PlayerId::One, position);
        app.update();
        assert!(!app.world().get::<RuntimeDoor>(door).unwrap().is_open);
    }
}
