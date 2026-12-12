use std::collections::BTreeMap;

use bevy::{ecs::system::SystemParam, prelude::*};

use crate::{
    input::{
        ActionBindingMapping, InputGate, InputMappings, MappedMovementIntent, MovementTransform,
        SemanticActionBuffer,
    },
    model::{
        AbilityKind, AbilityPreset, AbilitySlots, CharacterKind, PlayerId, PlayerIdentity,
        StableObjectId,
    },
    player::{PlayerBody, PlayerMovementSegment},
    state::{GameState, GameplaySet},
    world::level::{FeatureId, PresetId, WorldRect},
    world::lifecycle::LevelLifecycleConfig,
};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PlayerFeatureEffect {
    pub movement: Option<MovementTransform>,
    pub actions: Option<ActionBindingMapping>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AbilityExchange {
    SwapCurrentSlots,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct FeatureDefinition {
    pub player_effects: [PlayerFeatureEffect; 2],
    pub ability_exchange: Option<AbilityExchange>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FeatureRegistry {
    pub features: BTreeMap<FeatureId, FeatureDefinition>,
    pub ability_presets: BTreeMap<PresetId, AbilityPreset>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FeatureRequest {
    pub trigger_id: StableObjectId,
    pub feature_id: FeatureId,
    pub world_origin: Vec2,
}

#[derive(Component, Clone, Debug, PartialEq)]
pub struct OneShotTrap {
    pub id: StableObjectId,
    pub feature_id: FeatureId,
    pub bounds: WorldRect,
    pub consumed: bool,
}

#[derive(Resource, Default)]
pub struct PendingFeatureRequests(Vec<FeatureRequest>);

impl PendingFeatureRequests {
    pub fn enqueue(&mut self, trigger_id: StableObjectId, feature_id: FeatureId) {
        self.enqueue_at(trigger_id, feature_id, Vec2::ZERO);
    }

    pub fn enqueue_at(
        &mut self,
        trigger_id: StableObjectId,
        feature_id: FeatureId,
        world_origin: Vec2,
    ) {
        self.0.push(FeatureRequest {
            trigger_id,
            feature_id,
            world_origin,
        });
    }
}

#[derive(Message, Clone, Debug, PartialEq)]
pub struct FeatureApplied {
    pub trigger_id: StableObjectId,
    pub feature_id: FeatureId,
    pub world_origin: Vec2,
}

pub struct FeaturePlugin;

#[derive(SystemSet, Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum FeatureTransactionSet {
    Apply,
}

impl Plugin for FeaturePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PendingFeatureRequests>()
            .add_message::<FeatureApplied>()
            .add_systems(
                Update,
                detect_trap_entries
                    .in_set(GameplaySet::InteractionsAndTriggerCollection)
                    .run_if(in_state(GameState::Playing)),
            )
            .add_systems(
                Update,
                apply_feature_transactions
                    .in_set(FeatureTransactionSet::Apply)
                    .in_set(GameplaySet::FeatureApplication)
                    .run_if(in_state(GameState::Playing)),
            )
            .add_systems(
                Update,
                consume_applied_traps
                    .after(apply_feature_transactions)
                    .in_set(GameplaySet::FeatureApplication)
                    .run_if(in_state(GameState::Playing)),
            )
            .add_systems(OnEnter(GameState::Loading), clear_pending_feature_requests);
    }
}

fn clear_pending_feature_requests(mut requests: ResMut<PendingFeatureRequests>) {
    requests.0.clear();
}

impl FeatureRegistry {
    pub fn feature(&self, id: &FeatureId) -> Option<FeatureDefinition> {
        self.features.get(id).copied()
    }

    pub fn ability_preset(&self, id: &PresetId) -> Option<AbilityPreset> {
        self.ability_presets.get(id).copied()
    }

    pub fn feature_ids(&self) -> impl Iterator<Item = &str> {
        self.features.keys().map(FeatureId::as_str)
    }

    pub fn preset_ids(&self) -> impl Iterator<Item = &str> {
        self.ability_presets.keys().map(PresetId::as_str)
    }
}

impl Default for FeatureRegistry {
    fn default() -> Self {
        let inverted_movement = PlayerFeatureEffect {
            movement: Some(MovementTransform::Rotate180),
            actions: None,
        };
        Self {
            features: BTreeMap::from([
                (
                    FeatureId::new("invert_controls"),
                    FeatureDefinition {
                        player_effects: [inverted_movement; 2],
                        ability_exchange: None,
                    },
                ),
                (
                    FeatureId::new("swap_abilities"),
                    FeatureDefinition {
                        player_effects: [PlayerFeatureEffect::default(); 2],
                        ability_exchange: Some(AbilityExchange::SwapCurrentSlots),
                    },
                ),
            ]),
            ability_presets: BTreeMap::from([
                (
                    PresetId::new("intro_default"),
                    AbilityPreset::new(
                        AbilitySlots::starting_for(CharacterKind::Witch),
                        AbilitySlots::starting_for(CharacterKind::Druid),
                    ),
                ),
                (
                    PresetId::new("alternate_colors"),
                    AbilityPreset::new(
                        AbilitySlots::single(AbilityKind::BlueFireball),
                        AbilitySlots::single(AbilityKind::RedFireball),
                    ),
                ),
            ]),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct PreparedFeatureState {
    mappings: InputMappings,
    slots: [AbilitySlots; 2],
}

fn prepare_feature_state(
    definition: FeatureDefinition,
    mappings: InputMappings,
    slots: [AbilitySlots; 2],
) -> PreparedFeatureState {
    let mut next = PreparedFeatureState { mappings, slots };
    for (index, player) in PlayerId::ALL.into_iter().enumerate() {
        if let Some(movement) = definition.player_effects[index].movement {
            next.mappings.set_movement(player, movement);
        }
        if let Some(actions) = definition.player_effects[index].actions {
            next.mappings.set_actions(player, actions);
        }
    }
    if definition.ability_exchange == Some(AbilityExchange::SwapCurrentSlots) {
        next.slots.swap(0, 1);
    }
    next
}

fn order_and_deduplicate_requests(requests: Vec<FeatureRequest>) -> Vec<FeatureRequest> {
    let mut features_by_trigger = BTreeMap::<StableObjectId, BTreeMap<FeatureId, Vec2>>::new();
    for request in requests {
        features_by_trigger
            .entry(request.trigger_id)
            .or_default()
            .entry(request.feature_id)
            .or_insert(request.world_origin);
    }

    features_by_trigger
        .into_iter()
        .filter_map(|(trigger_id, mut features)| {
            if features.len() != 1 {
                return None;
            }
            let (feature_id, world_origin) = features.pop_first().expect("one feature was checked");
            Some(FeatureRequest {
                trigger_id,
                feature_id,
                world_origin,
            })
        })
        .collect()
}

#[derive(SystemParam)]
pub(crate) struct FeatureControls<'w> {
    requests: ResMut<'w, PendingFeatureRequests>,
    mappings: ResMut<'w, InputMappings>,
    movement_intents: ResMut<'w, MappedMovementIntent>,
    input_gate: ResMut<'w, InputGate>,
    action_buffer: ResMut<'w, SemanticActionBuffer>,
}

pub(crate) fn apply_feature_transactions(
    config: Res<LevelLifecycleConfig>,
    mut controls: FeatureControls,
    mut notifications: MessageWriter<FeatureApplied>,
    mut players: Query<(Entity, &PlayerIdentity, &mut AbilitySlots)>,
) {
    let pending = order_and_deduplicate_requests(std::mem::take(&mut controls.requests.0));
    for request in pending {
        let Some(definition) = config.feature_registry.feature(&request.feature_id) else {
            continue;
        };

        let mut entities = [None; 2];
        let mut current_slots = [None; 2];
        let mut duplicate_player = false;
        for (entity, identity, slots) in &mut players {
            let index = player_index(identity.player_id());
            if entities[index].replace(entity).is_some() {
                duplicate_player = true;
            }
            current_slots[index] = Some(*slots);
        }
        if duplicate_player || entities.iter().any(Option::is_none) {
            continue;
        }
        let [Some(first_entity), Some(second_entity)] = entities else {
            continue;
        };
        let [Some(first_slots), Some(second_slots)] = current_slots else {
            continue;
        };

        let prepared =
            prepare_feature_state(definition, *controls.mappings, [first_slots, second_slots]);

        if let Ok((_, _, mut slots)) = players.get_mut(first_entity) {
            *slots = prepared.slots[0];
        }
        if let Ok((_, _, mut slots)) = players.get_mut(second_entity) {
            *slots = prepared.slots[1];
        }
        *controls.mappings = prepared.mappings;
        controls.movement_intents.clear();
        controls.input_gate.block_until_neutral();
        controls.action_buffer.clear();
        notifications.write(FeatureApplied {
            trigger_id: request.trigger_id,
            feature_id: request.feature_id,
            world_origin: request.world_origin,
        });
    }
}

fn detect_trap_entries(
    players: Query<(&PlayerBody, &PlayerMovementSegment)>,
    traps: Query<&OneShotTrap>,
    mut requests: ResMut<PendingFeatureRequests>,
) {
    for trap in &traps {
        if trap.consumed
            || !players.iter().any(|(body, segment)| {
                segment_enters_trigger(segment.start, segment.end, body.half_extents, trap.bounds)
            })
        {
            continue;
        }
        requests.enqueue_at(
            trap.id,
            trap.feature_id.clone(),
            (trap.bounds.min + trap.bounds.max) / 2.0,
        );
    }
}

fn consume_applied_traps(
    mut applied: MessageReader<FeatureApplied>,
    mut traps: Query<&mut OneShotTrap>,
) {
    for notification in applied.read() {
        if let Some(mut trap) = traps.iter_mut().find(|trap| {
            trap.id == notification.trigger_id && trap.feature_id == notification.feature_id
        }) {
            trap.consumed = true;
        }
    }
}

fn segment_enters_trigger(
    start: Vec2,
    end: Vec2,
    player_half_extents: Vec2,
    bounds: WorldRect,
) -> bool {
    let expanded = WorldRect {
        min: bounds.min - player_half_extents,
        max: bounds.max + player_half_extents,
    };
    if point_in_rect(start, expanded) {
        return false;
    }

    let delta = end - start;
    let mut entry = 0.0_f32;
    let mut exit = 1.0_f32;
    for axis in 0..2 {
        let (origin, movement, minimum, maximum) = if axis == 0 {
            (start.x, delta.x, expanded.min.x, expanded.max.x)
        } else {
            (start.y, delta.y, expanded.min.y, expanded.max.y)
        };
        if movement == 0.0 {
            if origin < minimum || origin > maximum {
                return false;
            }
            continue;
        }
        let first = (minimum - origin) / movement;
        let second = (maximum - origin) / movement;
        entry = entry.max(first.min(second));
        exit = exit.min(first.max(second));
        if entry > exit {
            return false;
        }
    }
    exit >= 0.0 && entry <= 1.0
}

fn point_in_rect(point: Vec2, bounds: WorldRect) -> bool {
    point.x >= bounds.min.x
        && point.x <= bounds.max.x
        && point.y >= bounds.min.y
        && point.y <= bounds.max.y
}

fn player_index(player: PlayerId) -> usize {
    match player {
        PlayerId::One => 0,
        PlayerId::Two => 1,
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::*;

    use super::{
        AbilityExchange, FeatureApplied, FeatureDefinition, FeatureRegistry, OneShotTrap,
        PendingFeatureRequests, PlayerFeatureEffect, apply_feature_transactions,
        consume_applied_traps, detect_trap_entries, prepare_feature_state,
    };
    use crate::{
        abilities::AbilityResources,
        input::{
            ActionBindingMapping, InputGate, InputMappings, MappedMovementIntent,
            MovementTransform, SemanticAction, SemanticActionBuffer,
        },
        model::{AbilitySlots, CharacterKind, LevelId, PlayerId, PlayerIdentity, StableObjectId},
        player::{PlayerBody, PlayerFacing, PlayerMovementSegment},
        state::GameplaySet,
        world::{
            level::{FeatureId, WorldRect},
            lifecycle::LevelLifecycleConfig,
        },
    };

    #[derive(Resource, Default)]
    struct AppliedNotifications(Vec<FeatureApplied>);

    fn collect_notifications(
        mut reader: MessageReader<FeatureApplied>,
        mut collected: ResMut<AppliedNotifications>,
    ) {
        collected.0.extend(reader.read().cloned());
    }

    fn feature_test_app() -> App {
        let mut app = App::new();
        app.insert_resource(LevelLifecycleConfig::default())
            .init_resource::<PendingFeatureRequests>()
            .init_resource::<InputMappings>()
            .init_resource::<MappedMovementIntent>()
            .init_resource::<InputGate>()
            .init_resource::<SemanticActionBuffer>()
            .init_resource::<AppliedNotifications>()
            .add_message::<FeatureApplied>()
            .add_systems(
                Update,
                (
                    detect_trap_entries,
                    apply_feature_transactions,
                    consume_applied_traps,
                    collect_notifications,
                )
                    .chain()
                    .in_set(GameplaySet::FeatureApplication),
            );
        app
    }

    #[test]
    fn level_reset_discards_queued_feature_requests() {
        let mut requests = PendingFeatureRequests::default();
        requests.enqueue(
            StableObjectId::new(LevelId::new(1), 5),
            FeatureId::new("invert_controls"),
        );
        let mut app = App::new();
        app.insert_resource(requests)
            .add_systems(Update, super::clear_pending_feature_requests);

        app.update();

        assert!(
            app.world()
                .resource::<PendingFeatureRequests>()
                .0
                .is_empty()
        );
    }

    fn spawn_players(app: &mut App, slots: [AbilitySlots; 2]) -> [Entity; 2] {
        let first_resources = AbilityResources {
            mana_percent: 0.0,
            cooldown_remaining_seconds: 1.25,
        };
        let second_resources = AbilityResources {
            mana_percent: 82.0,
            cooldown_remaining_seconds: 0.5,
        };
        let first = app
            .world_mut()
            .spawn((
                PlayerIdentity::for_player(PlayerId::One),
                slots[0],
                first_resources,
                PlayerFacing(Vec2::X),
                PlayerBody {
                    half_extents: Vec2::splat(16.0),
                },
                PlayerMovementSegment::default(),
            ))
            .id();
        let second = app
            .world_mut()
            .spawn((
                PlayerIdentity::for_player(PlayerId::Two),
                slots[1],
                second_resources,
                PlayerFacing(Vec2::Y),
                PlayerBody {
                    half_extents: Vec2::splat(16.0),
                },
                PlayerMovementSegment::default(),
            ))
            .id();
        [first, second]
    }

    fn object_id(object: u32) -> StableObjectId {
        StableObjectId::new(LevelId::new(1), object)
    }

    fn spawn_trap(app: &mut App, object: u32, feature_id: &str) -> Entity {
        app.world_mut()
            .spawn(OneShotTrap {
                id: object_id(object),
                feature_id: FeatureId::new(feature_id),
                bounds: WorldRect {
                    min: Vec2::splat(-16.0),
                    max: Vec2::splat(16.0),
                },
                consumed: false,
            })
            .id()
    }

    fn set_segment(app: &mut App, player: Entity, start: Vec2, end: Vec2) {
        let mut segment = app
            .world_mut()
            .get_mut::<PlayerMovementSegment>(player)
            .unwrap();
        segment.start = start;
        segment.end = end;
    }

    fn run_requests(
        requests: &[(u32, &str)],
    ) -> (InputMappings, [AbilitySlots; 2], Vec<FeatureApplied>) {
        let mut app = feature_test_app();
        let players = spawn_players(
            &mut app,
            [
                AbilitySlots::starting_for(CharacterKind::Witch),
                AbilitySlots::starting_for(CharacterKind::Druid),
            ],
        );
        {
            let mut config = app.world_mut().resource_mut::<LevelLifecycleConfig>();
            for (name, transform) in [
                ("rotate_90", MovementTransform::Rotate90),
                ("rotate_180", MovementTransform::Rotate180),
            ] {
                config.feature_registry.features.insert(
                    FeatureId::new(name),
                    FeatureDefinition {
                        player_effects: [
                            PlayerFeatureEffect {
                                movement: Some(transform),
                                actions: None,
                            },
                            PlayerFeatureEffect::default(),
                        ],
                        ability_exchange: None,
                    },
                );
            }
        }
        for (trigger_id, feature_id) in requests {
            app.world_mut()
                .resource_mut::<PendingFeatureRequests>()
                .enqueue(object_id(*trigger_id), FeatureId::new(*feature_id));
        }

        app.update();

        (
            *app.world().resource::<InputMappings>(),
            [
                *app.world().get::<AbilitySlots>(players[0]).unwrap(),
                *app.world().get::<AbilitySlots>(players[1]).unwrap(),
            ],
            app.world().resource::<AppliedNotifications>().0.clone(),
        )
    }

    #[test]
    fn default_registry_is_predefined_and_ordered() {
        let first = FeatureRegistry::default();
        let second = FeatureRegistry::default();

        assert_eq!(first, second);
        assert_eq!(
            first.feature_ids().collect::<Vec<_>>(),
            ["invert_controls", "swap_abilities"]
        );
        assert_eq!(
            first.preset_ids().collect::<Vec<_>>(),
            ["alternate_colors", "intro_default"]
        );
        assert!(first.feature(&FeatureId::new("unknown")).is_none());
        let invert = first.feature(&FeatureId::new("invert_controls")).unwrap();
        assert_eq!(
            invert.player_effects,
            [PlayerFeatureEffect {
                movement: Some(MovementTransform::Rotate180),
                actions: None,
            }; 2]
        );
        assert_eq!(invert.ability_exchange, None);
        let swap = first.feature(&FeatureId::new("swap_abilities")).unwrap();
        assert_eq!(swap.player_effects, [PlayerFeatureEffect::default(); 2]);
        assert_eq!(
            swap.ability_exchange,
            Some(AbilityExchange::SwapCurrentSlots)
        );
    }

    #[test]
    fn definitions_include_both_players_and_combine_independent_categories() {
        let definition = FeatureDefinition {
            player_effects: [
                PlayerFeatureEffect {
                    movement: Some(MovementTransform::Rotate90),
                    actions: Some(ActionBindingMapping::SwapCastAndInteract),
                },
                PlayerFeatureEffect {
                    movement: None,
                    actions: Some(ActionBindingMapping::Standard),
                },
            ],
            ability_exchange: Some(AbilityExchange::SwapCurrentSlots),
        };

        assert_eq!(
            definition.player_effects[0].movement,
            Some(MovementTransform::Rotate90)
        );
        assert_eq!(
            definition.player_effects[0].actions,
            Some(ActionBindingMapping::SwapCastAndInteract)
        );
        assert_eq!(definition.player_effects[1].movement, None);
        assert_eq!(
            definition.player_effects[1].actions,
            Some(ActionBindingMapping::Standard)
        );
        assert_eq!(
            definition.ability_exchange,
            Some(AbilityExchange::SwapCurrentSlots)
        );
    }

    #[test]
    fn swapping_twice_restores_both_ability_slot_assignments() {
        let witch = AbilitySlots::starting_for(CharacterKind::Witch);
        let druid = AbilitySlots::starting_for(CharacterKind::Druid);
        let definition = FeatureDefinition {
            ability_exchange: Some(AbilityExchange::SwapCurrentSlots),
            ..default()
        };

        let once = prepare_feature_state(definition, InputMappings::default(), [witch, druid]);
        let twice = prepare_feature_state(definition, once.mappings, once.slots);

        assert_eq!(once.slots, [druid, witch]);
        assert_eq!(twice.slots, [witch, druid]);
    }

    #[test]
    fn repeated_absolute_movement_replacement_does_not_accumulate() {
        let definition = FeatureRegistry::default()
            .feature(&FeatureId::new("invert_controls"))
            .unwrap();
        let initial = InputMappings::default();

        let once = prepare_feature_state(
            definition,
            initial,
            [
                AbilitySlots::starting_for(CharacterKind::Witch),
                AbilitySlots::starting_for(CharacterKind::Druid),
            ],
        );
        let twice = prepare_feature_state(definition, once.mappings, once.slots);

        assert_eq!(
            once.mappings.movement(PlayerId::One),
            MovementTransform::Rotate180
        );
        assert_eq!(twice.mappings, once.mappings);
    }

    #[test]
    fn independent_categories_preserve_unmentioned_mappings() {
        let mut initial = InputMappings::default();
        initial.set_movement(PlayerId::One, MovementTransform::Rotate90);
        initial.set_actions(PlayerId::One, ActionBindingMapping::SwapCastAndInteract);
        initial.set_movement(PlayerId::Two, MovementTransform::InvertY);
        let definition = FeatureDefinition {
            player_effects: [
                PlayerFeatureEffect {
                    movement: Some(MovementTransform::Rotate180),
                    actions: None,
                },
                PlayerFeatureEffect {
                    movement: None,
                    actions: Some(ActionBindingMapping::Standard),
                },
            ],
            ability_exchange: None,
        };
        let slots = [
            AbilitySlots::starting_for(CharacterKind::Witch),
            AbilitySlots::starting_for(CharacterKind::Druid),
        ];

        let prepared = prepare_feature_state(definition, initial, slots);

        assert_eq!(
            prepared.mappings.movement(PlayerId::One),
            MovementTransform::Rotate180
        );
        assert_eq!(
            prepared
                .mappings
                .map_action(PlayerId::One, SemanticAction::Cast),
            SemanticAction::Interact
        );
        assert_eq!(
            prepared.mappings.movement(PlayerId::Two),
            MovementTransform::InvertY
        );
        assert_eq!(
            prepared
                .mappings
                .map_action(PlayerId::Two, SemanticAction::Cast),
            SemanticAction::Cast
        );
        assert_eq!(prepared.slots, slots);
    }

    #[test]
    fn transaction_preserves_player_resources_clears_stale_intents_and_notifies_after_commit() {
        let mut app = feature_test_app();
        let slots = [
            AbilitySlots::starting_for(CharacterKind::Witch),
            AbilitySlots::starting_for(CharacterKind::Druid),
        ];
        let players = spawn_players(&mut app, slots);
        let resources_before = *app.world().get::<AbilityResources>(players[0]).unwrap();
        let partner_resources_before = *app.world().get::<AbilityResources>(players[1]).unwrap();
        app.world_mut()
            .resource_mut::<InputMappings>()
            .set_movement(PlayerId::Two, MovementTransform::InvertY);
        app.world_mut()
            .resource_mut::<MappedMovementIntent>()
            .set_for_test(PlayerId::One, Vec2::X);
        app.world_mut()
            .resource_mut::<SemanticActionBuffer>()
            .push_for_test(crate::input::ActionEdge {
                player: PlayerId::One,
                action: SemanticAction::Cast,
            });
        app.world_mut()
            .resource_mut::<SemanticActionBuffer>()
            .push_for_test(crate::input::ActionEdge {
                player: PlayerId::Two,
                action: SemanticAction::Interact,
            });

        let definition = FeatureDefinition {
            player_effects: [
                PlayerFeatureEffect {
                    movement: Some(MovementTransform::Rotate180),
                    actions: None,
                },
                PlayerFeatureEffect {
                    movement: None,
                    actions: Some(ActionBindingMapping::SwapCastAndInteract),
                },
            ],
            ability_exchange: Some(AbilityExchange::SwapCurrentSlots),
        };
        app.world_mut()
            .resource_mut::<LevelLifecycleConfig>()
            .feature_registry
            .features
            .insert(FeatureId::new("combined"), definition);
        let trigger_id = object_id(42);
        app.world_mut()
            .resource_mut::<PendingFeatureRequests>()
            .enqueue_at(
                trigger_id,
                FeatureId::new("combined"),
                Vec2::new(96.0, -64.0),
            );

        app.update();

        assert_eq!(
            app.world().get::<PlayerIdentity>(players[0]),
            Some(&PlayerIdentity::for_player(PlayerId::One))
        );
        assert_eq!(
            app.world().get::<PlayerIdentity>(players[1]),
            Some(&PlayerIdentity::for_player(PlayerId::Two))
        );
        assert_eq!(app.world().get::<AbilitySlots>(players[0]), Some(&slots[1]));
        assert_eq!(app.world().get::<AbilitySlots>(players[1]), Some(&slots[0]));
        assert_eq!(
            app.world().get::<AbilityResources>(players[0]),
            Some(&resources_before)
        );
        assert_eq!(
            app.world().get::<AbilityResources>(players[1]),
            Some(&partner_resources_before)
        );
        assert_eq!(
            app.world().get::<PlayerFacing>(players[0]),
            Some(&PlayerFacing(Vec2::X))
        );
        assert_eq!(
            app.world()
                .resource::<InputMappings>()
                .movement(PlayerId::One),
            MovementTransform::Rotate180
        );
        assert_eq!(
            app.world()
                .resource::<InputMappings>()
                .movement(PlayerId::Two),
            MovementTransform::InvertY
        );
        assert_eq!(
            app.world()
                .resource::<InputMappings>()
                .map_action(PlayerId::Two, SemanticAction::Cast),
            SemanticAction::Interact
        );
        assert_eq!(
            app.world()
                .resource::<MappedMovementIntent>()
                .get(PlayerId::One),
            Vec2::ZERO
        );
        assert!(app.world().resource::<InputGate>().is_blocked());
        assert!(
            app.world_mut()
                .resource_mut::<SemanticActionBuffer>()
                .take_pending()
                .is_empty()
        );
        assert_eq!(
            app.world().resource::<AppliedNotifications>().0,
            [FeatureApplied {
                trigger_id,
                feature_id: FeatureId::new("combined"),
                world_origin: Vec2::new(96.0, -64.0),
            }]
        );
    }

    #[test]
    fn missing_player_leaves_feature_state_unchanged() {
        let mut app = feature_test_app();
        let slots = AbilitySlots::starting_for(CharacterKind::Witch);
        let player = app
            .world_mut()
            .spawn((PlayerIdentity::for_player(PlayerId::One), slots))
            .id();
        app.world_mut()
            .resource_mut::<PendingFeatureRequests>()
            .enqueue(object_id(43), FeatureId::new("invert_controls"));

        app.update();

        assert_eq!(app.world().get::<AbilitySlots>(player), Some(&slots));
        assert_eq!(
            app.world()
                .resource::<InputMappings>()
                .movement(PlayerId::One),
            MovementTransform::Identity
        );
        assert!(!app.world().resource::<InputGate>().is_blocked());
        assert!(app.world().resource::<AppliedNotifications>().0.is_empty());
    }

    #[test]
    fn duplicate_trigger_requests_apply_and_notify_once() {
        let (mappings, slots, notifications) =
            run_requests(&[(7, "swap_abilities"), (7, "swap_abilities")]);

        assert_eq!(
            slots,
            [
                AbilitySlots::starting_for(CharacterKind::Druid),
                AbilitySlots::starting_for(CharacterKind::Witch),
            ]
        );
        assert_eq!(mappings, InputMappings::default());
        assert_eq!(
            notifications,
            [FeatureApplied {
                trigger_id: object_id(7),
                feature_id: FeatureId::new("swap_abilities"),
                world_origin: Vec2::ZERO,
            }]
        );
    }

    #[test]
    fn reversing_distinct_trigger_requests_keeps_commit_state_and_event_order() {
        let forward = run_requests(&[(20, "rotate_180"), (10, "rotate_90")]);
        let reverse = run_requests(&[(10, "rotate_90"), (20, "rotate_180")]);

        assert_eq!(forward, reverse);
        assert_eq!(
            forward.0.movement(PlayerId::One),
            MovementTransform::Rotate180
        );
        assert_eq!(
            forward
                .2
                .iter()
                .map(|notification| notification.trigger_id)
                .collect::<Vec<_>>(),
            [object_id(10), object_id(20)]
        );
    }

    #[test]
    fn conflicting_feature_requests_for_one_trigger_are_rejected() {
        let (mappings, slots, notifications) =
            run_requests(&[(7, "swap_abilities"), (7, "invert_controls")]);

        assert_eq!(mappings, InputMappings::default());
        assert_eq!(
            slots,
            [
                AbilitySlots::starting_for(CharacterKind::Witch),
                AbilitySlots::starting_for(CharacterKind::Druid),
            ]
        );
        assert!(notifications.is_empty());
    }

    #[test]
    fn either_player_can_cross_a_trap_without_tunneling() {
        for triggering_player in PlayerId::ALL {
            let mut app = feature_test_app();
            let players = spawn_players(
                &mut app,
                [
                    AbilitySlots::starting_for(CharacterKind::Witch),
                    AbilitySlots::starting_for(CharacterKind::Druid),
                ],
            );
            let trap = spawn_trap(&mut app, 5, "invert_controls");
            let active_index = usize::from(triggering_player == PlayerId::Two);
            set_segment(
                &mut app,
                players[active_index],
                Vec2::new(-100.0, 0.0),
                Vec2::new(100.0, 0.0),
            );
            set_segment(
                &mut app,
                players[1 - active_index],
                Vec2::new(0.0, 100.0),
                Vec2::new(0.0, 100.0),
            );

            app.update();

            assert!(app.world().get::<OneShotTrap>(trap).unwrap().consumed);
            assert_eq!(
                app.world()
                    .resource::<InputMappings>()
                    .movement(PlayerId::One),
                MovementTransform::Rotate180
            );
            assert_eq!(app.world().resource::<AppliedNotifications>().0.len(), 1);
            assert_eq!(
                app.world().resource::<AppliedNotifications>().0[0].world_origin,
                Vec2::ZERO
            );
        }
    }

    #[test]
    fn simultaneous_entry_commits_once_and_reentry_does_nothing() {
        let mut app = feature_test_app();
        let slots = [
            AbilitySlots::starting_for(CharacterKind::Witch),
            AbilitySlots::starting_for(CharacterKind::Druid),
        ];
        let players = spawn_players(&mut app, slots);
        let trap = spawn_trap(&mut app, 6, "swap_abilities");
        for player in players {
            set_segment(
                &mut app,
                player,
                Vec2::new(-100.0, 0.0),
                Vec2::new(100.0, 0.0),
            );
        }

        app.update();

        assert!(app.world().get::<OneShotTrap>(trap).unwrap().consumed);
        assert_eq!(app.world().get::<AbilitySlots>(players[0]), Some(&slots[1]));
        assert_eq!(app.world().get::<AbilitySlots>(players[1]), Some(&slots[0]));
        assert_eq!(app.world().resource::<AppliedNotifications>().0.len(), 1);

        for player in players {
            set_segment(
                &mut app,
                player,
                Vec2::new(-100.0, 0.0),
                Vec2::new(100.0, 0.0),
            );
        }
        app.update();

        assert_eq!(app.world().get::<AbilitySlots>(players[0]), Some(&slots[1]));
        assert_eq!(app.world().get::<AbilitySlots>(players[1]), Some(&slots[0]));
        assert_eq!(app.world().resource::<AppliedNotifications>().0.len(), 1);
    }

    #[test]
    fn failed_activation_does_not_consume_the_trap() {
        let mut app = feature_test_app();
        let players = spawn_players(
            &mut app,
            [
                AbilitySlots::starting_for(CharacterKind::Witch),
                AbilitySlots::starting_for(CharacterKind::Druid),
            ],
        );
        let trap = spawn_trap(&mut app, 8, "late_registration");
        set_segment(
            &mut app,
            players[0],
            Vec2::new(-100.0, 0.0),
            Vec2::new(100.0, 0.0),
        );

        app.update();

        assert!(!app.world().get::<OneShotTrap>(trap).unwrap().consumed);
        assert!(app.world().resource::<AppliedNotifications>().0.is_empty());

        app.world_mut()
            .resource_mut::<LevelLifecycleConfig>()
            .feature_registry
            .features
            .insert(
                FeatureId::new("late_registration"),
                FeatureDefinition::default(),
            );
        set_segment(
            &mut app,
            players[0],
            Vec2::new(-100.0, 0.0),
            Vec2::new(100.0, 0.0),
        );
        app.update();

        assert!(app.world().get::<OneShotTrap>(trap).unwrap().consumed);
        assert_eq!(app.world().resource::<AppliedNotifications>().0.len(), 1);
    }
}
