use std::collections::{BTreeMap, BTreeSet};

use bevy::prelude::*;

use crate::{
    features::{FeatureApplied, PendingFeatureRequests},
    input::{SemanticAction, SemanticActionBuffer},
    model::{GameTuning, PlayerIdentity, StableObjectId},
    state::{GameState, GameplaySet},
    world::level::{FeatureId, LevelDefinition, LevelObject, WorldRect},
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
            .add_systems(
                Update,
                interact_with_checkpoints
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

fn interact_with_checkpoints(
    tuning: Res<GameTuning>,
    players: Query<(&PlayerIdentity, &Transform)>,
    checkpoints: Query<&AuthoredCheckpoint>,
    mut runtime: ResMut<CheckpointRuntime>,
    mut actions: ResMut<SemanticActionBuffer>,
    mut requests: ResMut<PendingFeatureRequests>,
) {
    let interaction_range = tuning.interaction_range_tiles * tuning.tile_size_world_units;
    let max_distance_squared = interaction_range * interaction_range;
    for action in actions.take_action(SemanticAction::Interact) {
        let Some(position) = players.iter().find_map(|(identity, transform)| {
            (identity.player_id() == action.player).then_some(transform.translation.truncate())
        }) else {
            continue;
        };
        let mut eligible: Vec<_> = checkpoints
            .iter()
            .filter_map(|checkpoint| {
                if runtime.activation_state(checkpoint.id)
                    != Some(CheckpointActivationState::Available)
                {
                    return None;
                }
                let distance_squared = squared_distance_to_bounds(position, checkpoint.bounds);
                (distance_squared <= max_distance_squared).then_some((
                    distance_squared,
                    checkpoint.id,
                    checkpoint.feature_id.clone(),
                ))
            })
            .collect();
        eligible.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
        if let Some((_, id, feature_id)) = eligible.into_iter().next()
            && runtime.begin_activation(id)
        {
            let checkpoint = checkpoints
                .iter()
                .find(|checkpoint| checkpoint.id == id)
                .expect("selected checkpoint is still present");
            requests.enqueue_at(
                id,
                feature_id,
                (checkpoint.bounds.min + checkpoint.bounds.max) / 2.0,
            );
        }
    }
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
        INITIAL_CHECKPOINT_CHARGES, finalize_checkpoint_activations, interact_with_checkpoints,
    };
    use crate::features::{FeatureApplied, PendingFeatureRequests, apply_feature_transactions};
    use crate::input::{
        ActionBindingMapping, ActionEdge, InputGate, InputMappings, MappedMovementIntent,
        SemanticAction, SemanticActionBuffer,
    };
    use crate::{
        model::{
            AbilityKind, AbilitySlot, AbilitySlots, GameTuning, LevelId, PlayerId, PlayerIdentity,
            StableObjectId,
        },
        world::{
            level::{FeatureId, LevelDefinition, LevelObject, WorldRect},
            lifecycle::LevelLifecycleConfig,
        },
    };

    #[derive(Resource, Default)]
    struct AppliedFeatures(Vec<FeatureApplied>);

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
            .insert_resource(runtime)
            .init_resource::<PendingFeatureRequests>()
            .init_resource::<InputMappings>()
            .init_resource::<MappedMovementIntent>()
            .init_resource::<InputGate>()
            .init_resource::<SemanticActionBuffer>()
            .init_resource::<AppliedFeatures>()
            .add_message::<FeatureApplied>()
            .add_systems(
                Update,
                (
                    interact_with_checkpoints,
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
                Transform::default(),
            ));
        }
        (app, checkpoints)
    }

    fn player_entity(app: &mut App, player: PlayerId) -> Entity {
        let world = app.world_mut();
        world
            .query::<(Entity, &PlayerIdentity)>()
            .iter(world)
            .find_map(|(entity, identity)| (identity.player_id() == player).then_some(entity))
            .expect("player should be spawned")
    }

    fn set_player_position(app: &mut App, player: PlayerId, position: Vec2) {
        let entity = player_entity(app, player);
        app.world_mut()
            .get_mut::<Transform>(entity)
            .unwrap()
            .translation = position.extend(0.0);
    }

    fn push_mapped_action(app: &mut App, player: PlayerId, raw_action: SemanticAction) {
        let action = app
            .world()
            .resource::<InputMappings>()
            .map_action(player, raw_action);
        app.world_mut()
            .resource_mut::<SemanticActionBuffer>()
            .push_for_test(ActionEdge { player, action });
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
    fn walking_over_a_checkpoint_does_not_activate_it() {
        let (mut app, checkpoints) = checkpoint_test_app();
        let first = StableObjectId::new(LevelId::new(7), 6);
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
    fn remapped_interact_activates_the_nearest_checkpoint() {
        let (mut app, checkpoints) = checkpoint_test_app();
        let first = StableObjectId::new(LevelId::new(7), 6);
        set_player_position(&mut app, PlayerId::One, checkpoints[&6].0);
        app.world_mut()
            .resource_mut::<InputMappings>()
            .set_actions(PlayerId::One, ActionBindingMapping::SwapCastAndInteract);
        push_mapped_action(&mut app, PlayerId::One, SemanticAction::Cast);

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
    fn interaction_outside_the_configured_range_does_nothing() {
        let (mut app, checkpoints) = checkpoint_test_app();
        let first = StableObjectId::new(LevelId::new(7), 6);
        set_player_position(
            &mut app,
            PlayerId::One,
            checkpoints[&6].0 + Vec2::splat(256.0),
        );
        push_mapped_action(&mut app, PlayerId::One, SemanticAction::Interact);

        app.update();

        let runtime = app.world().resource::<CheckpointRuntime>();
        assert_eq!(runtime.current(), CheckpointId::Start);
        assert_eq!(
            runtime.activation_state(first),
            Some(CheckpointActivationState::Available)
        );
    }

    #[test]
    fn nearest_checkpoint_wins_and_equal_distance_uses_stable_id() {
        let (mut app, checkpoints) = checkpoint_test_app();
        let first = StableObjectId::new(LevelId::new(7), 6);
        let position = (checkpoints[&6].0 + checkpoints[&12].0) / 2.0;
        set_player_position(&mut app, PlayerId::One, position);
        app.world_mut()
            .resource_mut::<GameTuning>()
            .interaction_range_tiles = 64.0;
        push_mapped_action(&mut app, PlayerId::One, SemanticAction::Interact);

        app.update();

        assert_eq!(
            app.world().resource::<CheckpointRuntime>().current(),
            CheckpointId::Authored(first)
        );
    }

    #[test]
    fn simultaneous_interactions_activate_a_checkpoint_once() {
        let (mut app, checkpoints) = checkpoint_test_app();
        let first = StableObjectId::new(LevelId::new(7), 6);
        for player in PlayerId::ALL {
            set_player_position(&mut app, player, checkpoints[&6].0);
            push_mapped_action(&mut app, player, SemanticAction::Interact);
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
        push_mapped_action(&mut app, PlayerId::One, SemanticAction::Interact);
        app.update();

        set_player_position(&mut app, PlayerId::One, checkpoints[&12].0);
        push_mapped_action(&mut app, PlayerId::One, SemanticAction::Interact);
        app.update();
        assert_eq!(
            app.world().resource::<CheckpointRuntime>().current(),
            CheckpointId::Authored(second)
        );

        set_player_position(&mut app, PlayerId::One, checkpoints[&6].0);
        push_mapped_action(&mut app, PlayerId::One, SemanticAction::Interact);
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
        push_mapped_action(&mut app, PlayerId::One, SemanticAction::Interact);

        app.update();

        let runtime = app.world().resource::<CheckpointRuntime>();
        assert_eq!(runtime.current(), CheckpointId::Start);
        assert_eq!(
            runtime.activation_state(first),
            Some(CheckpointActivationState::Available)
        );
    }
}
