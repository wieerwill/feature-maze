use bevy::prelude::*;

#[cfg(debug_assertions)]
use crate::{
    features::PendingFeatureRequests,
    model::{AbilityKind, LevelId, PlayerId, PlayerIdentity, StableObjectId},
    player::PlayerBody,
    state::{GameState, GameplaySet},
    world::{
        level::{CollisionGeometry, FeatureId, LevelObject, WorldRect},
        lifecycle::AuthoredLevelObject,
    },
};

#[cfg(debug_assertions)]
#[derive(Resource, Default)]
struct DebugSettings {
    colliders_visible: bool,
}

pub struct DebugPlugin;

impl Plugin for DebugPlugin {
    fn build(&self, app: &mut App) {
        #[cfg(debug_assertions)]
        app.init_resource::<DebugSettings>()
            .add_systems(
                Update,
                (handle_debug_test_commands, request_level_reset)
                    .chain()
                    .after(GameplaySet::CameraAndHud)
                    .run_if(is_resettable_state),
            )
            .add_systems(
                Update,
                draw_collision_overlay.run_if(collider_overlay_visible),
            );
        #[cfg(not(debug_assertions))]
        let _ = app;
    }
}

#[cfg(debug_assertions)]
fn is_resettable_state(state: Res<State<GameState>>) -> bool {
    matches!(
        *state.get(),
        GameState::Playing | GameState::Paused | GameState::Complete
    )
}

#[cfg(debug_assertions)]
fn handle_debug_test_commands(
    keyboard: Res<ButtonInput<KeyCode>>,
    state: Res<State<GameState>>,
    mut settings: ResMut<DebugSettings>,
    mut requests: ResMut<PendingFeatureRequests>,
    players: Query<(&PlayerIdentity, &Transform)>,
) {
    if keyboard.just_pressed(KeyCode::F3) {
        settings.colliders_visible = !settings.colliders_visible;
    }
    if *state.get() != GameState::Playing {
        return;
    }

    let mut centers = [None; 2];
    for (identity, transform) in &players {
        let index = match identity.player_id() {
            PlayerId::One => 0,
            PlayerId::Two => 1,
        };
        centers[index] = Some(transform.translation.truncate());
    }
    let [Some(first), Some(second)] = centers else {
        return;
    };
    let origin = (first + second) / 2.0;

    if keyboard.just_pressed(KeyCode::F1) {
        requests.enqueue_at(
            StableObjectId::new(LevelId::new(u32::MAX), 1),
            FeatureId::new("invert_controls"),
            origin,
        );
    }
    if keyboard.just_pressed(KeyCode::F2) {
        requests.enqueue_at(
            StableObjectId::new(LevelId::new(u32::MAX), 2),
            FeatureId::new("swap_abilities"),
            origin,
        );
    }
}

#[cfg(debug_assertions)]
fn collider_overlay_visible(settings: Res<DebugSettings>, state: Res<State<GameState>>) -> bool {
    settings.colliders_visible && matches!(*state.get(), GameState::Playing | GameState::Paused)
}

#[cfg(debug_assertions)]
fn draw_collision_overlay(
    geometry: Res<CollisionGeometry>,
    players: Query<(&PlayerIdentity, &PlayerBody, &Transform)>,
    objects: Query<&AuthoredLevelObject>,
    mut gizmos: Gizmos,
) {
    let mut draw_rect = |bounds: WorldRect, color: Color| {
        gizmos.rect_2d(
            (bounds.min + bounds.max) / 2.0,
            bounds.max - bounds.min,
            color,
        );
    };

    if let Some(bounds) = geometry.bounds {
        draw_rect(bounds, Color::srgb(0.9, 0.9, 0.9));
    }
    for bounds in &geometry.solids {
        draw_rect(*bounds, Color::srgb(1.0, 0.24, 0.18));
    }
    for traversal in &geometry.traversals {
        let color = match traversal.allowed_character {
            crate::model::CharacterKind::Witch => Color::srgb(0.88, 0.45, 0.92),
            crate::model::CharacterKind::Druid => Color::srgb(0.35, 0.9, 0.45),
        };
        draw_rect(traversal.bounds, color);
    }
    for barrier in &geometry.barriers {
        let color = match barrier.color {
            AbilityKind::RedFireball => Color::srgb(1.0, 0.2, 0.16),
            AbilityKind::BlueFireball => Color::srgb(0.24, 0.46, 1.0),
        };
        draw_rect(barrier.bounds, color);
    }
    for (identity, body, transform) in &players {
        let center = transform.translation.truncate();
        let bounds = WorldRect {
            min: center - body.half_extents,
            max: center + body.half_extents,
        };
        let color = match identity.player_id() {
            PlayerId::One => Color::srgb(1.0, 0.7, 0.95),
            PlayerId::Two => Color::srgb(0.65, 1.0, 0.65),
        };
        draw_rect(bounds, color);
    }
    for object in &objects {
        if let LevelObject::Goal { bounds, .. } = &object.0 {
            draw_rect(*bounds, Color::srgb(1.0, 0.9, 0.25));
        }
    }
}

#[cfg(debug_assertions)]
fn request_level_reset(
    keyboard: Res<ButtonInput<KeyCode>>,
    state: Res<State<GameState>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if keyboard.just_pressed(KeyCode::KeyR) {
        state
            .get()
            .request_transition(GameState::Loading, &mut next_state);
    }
}

#[cfg(all(test, debug_assertions))]
mod tests {
    use bevy::{prelude::*, state::app::StatesPlugin};

    use super::DebugPlugin;
    use crate::{
        features::FeaturePlugin,
        input::{InputGate, InputMappings, MappedMovementIntent, SemanticActionBuffer},
        model::{AbilityKind, AbilitySlot, AbilitySlots, CharacterKind, PlayerId, PlayerIdentity},
        state::{GameFlowPlugin, GameState},
        world::lifecycle::LevelLifecycleConfig,
    };

    fn test_app() -> App {
        let mut app = App::new();
        app.add_plugins(StatesPlugin)
            .add_plugins(GameFlowPlugin)
            .insert_resource(LevelLifecycleConfig::default())
            .init_resource::<InputMappings>()
            .init_resource::<MappedMovementIntent>()
            .init_resource::<InputGate>()
            .init_resource::<SemanticActionBuffer>()
            .add_plugins(FeaturePlugin)
            .add_plugins(DebugPlugin)
            .init_resource::<ButtonInput<KeyCode>>();
        app.update();
        app
    }

    fn transition(app: &mut App, from: GameState, to: GameState) {
        from.request_transition(
            to,
            &mut app.world_mut().resource_mut::<NextState<GameState>>(),
        );
        app.update();
    }

    #[test]
    fn reset_key_reloads_active_paused_and_completed_games() {
        let mut app = test_app();
        transition(&mut app, GameState::Lobby, GameState::Loading);
        transition(&mut app, GameState::Loading, GameState::Playing);

        for state in [GameState::Playing, GameState::Paused, GameState::Complete] {
            if *app.world().resource::<State<GameState>>().get() != state {
                let current = *app.world().resource::<State<GameState>>().get();
                transition(&mut app, current, state);
            }
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(KeyCode::KeyR);
            app.update();
            app.update();
            assert_eq!(
                *app.world().resource::<State<GameState>>().get(),
                GameState::Loading
            );
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .reset(KeyCode::KeyR);
            transition(&mut app, GameState::Loading, GameState::Playing);
        }
    }

    #[test]
    fn reset_key_does_not_leave_the_lobby() {
        let mut app = test_app();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyR);
        app.update();
        assert_eq!(
            *app.world().resource::<State<GameState>>().get(),
            GameState::Lobby
        );
    }

    #[test]
    fn debug_feature_keys_apply_registered_mapping_and_ability_features() {
        let mut app = test_app();
        transition(&mut app, GameState::Lobby, GameState::Loading);
        transition(&mut app, GameState::Loading, GameState::Playing);
        let witch = app
            .world_mut()
            .spawn((
                PlayerIdentity::for_player(PlayerId::One),
                AbilitySlots::starting_for(CharacterKind::Witch),
                Transform::from_xyz(-16.0, 0.0, 0.0),
            ))
            .id();
        let druid = app
            .world_mut()
            .spawn((
                PlayerIdentity::for_player(PlayerId::Two),
                AbilitySlots::starting_for(CharacterKind::Druid),
                Transform::from_xyz(16.0, 0.0, 0.0),
            ))
            .id();

        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::F1);
        app.update();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .reset(KeyCode::F1);
        app.update();
        assert_eq!(
            app.world()
                .resource::<InputMappings>()
                .movement(PlayerId::One),
            crate::input::MovementTransform::Rotate180
        );
        assert_eq!(
            app.world()
                .resource::<InputMappings>()
                .movement(PlayerId::Two),
            crate::input::MovementTransform::Rotate180
        );

        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::F2);
        app.update();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .reset(KeyCode::F2);
        app.update();
        assert_eq!(
            app.world()
                .get::<AbilitySlots>(witch)
                .unwrap()
                .get(AbilitySlot::One),
            Some(AbilityKind::BlueFireball)
        );
        assert_eq!(
            app.world()
                .get::<AbilitySlots>(druid)
                .unwrap()
                .get(AbilitySlot::One),
            Some(AbilityKind::RedFireball)
        );
    }
}
