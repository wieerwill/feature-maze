use bevy::prelude::*;

use crate::{
    model::{PlayerId, PlayerIdentity},
    player::PlayerBody,
    state::{GameState, GameplaySet},
    world::{level::LevelObject, lifecycle::AuthoredLevelObject},
};

#[derive(Component)]
struct CompletionOverlay;

pub struct GoalPlugin;

impl Plugin for GoalPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            evaluate_goal
                .in_set(GameplaySet::GoalEvaluation)
                .run_if(in_state(GameState::Playing)),
        )
        .add_systems(OnEnter(GameState::Complete), spawn_completion_overlay)
        .add_systems(OnExit(GameState::Complete), despawn_completion_overlay);
    }
}

fn evaluate_goal(
    goals: Query<&AuthoredLevelObject>,
    players: Query<(&PlayerIdentity, &PlayerBody, &Transform)>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    let Some(bounds) = goals.iter().find_map(|object| match &object.0 {
        LevelObject::Goal { bounds, .. } => Some(*bounds),
        _ => None,
    }) else {
        return;
    };

    let mut inside = [false; 2];
    for (identity, body, transform) in &players {
        let index = match identity.player_id() {
            PlayerId::One => 0,
            PlayerId::Two => 1,
        };
        inside[index] |= overlaps_goal(transform.translation.truncate(), body.half_extents, bounds);
    }

    if inside.into_iter().all(|is_inside| is_inside) {
        GameState::Playing.request_transition(GameState::Complete, &mut next_state);
    }
}

fn overlaps_goal(center: Vec2, half_extents: Vec2, bounds: crate::world::level::WorldRect) -> bool {
    center.x + half_extents.x > bounds.min.x
        && center.x - half_extents.x < bounds.max.x
        && center.y + half_extents.y > bounds.min.y
        && center.y - half_extents.y < bounds.max.y
}

fn spawn_completion_overlay(mut commands: Commands) {
    commands.spawn((
        Name::new("Level completion overlay"),
        CompletionOverlay,
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            right: px(0),
            top: px(0),
            bottom: px(0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            row_gap: px(12),
            ..default()
        },
        BackgroundColor(Color::srgba(0.03, 0.05, 0.04, 0.82)),
        ZIndex(200),
        children![
            (
                Text::new("LEVEL COMPLETE"),
                TextFont::from_font_size(42.0),
                TextColor(Color::srgb(0.92, 0.84, 0.55)),
            ),
            (
                Text::new("Both players reached the goal. Press R to restart."),
                TextFont::from_font_size(20.0),
                TextColor(Color::srgb(0.96, 0.96, 0.9)),
            ),
        ],
    ));
}

fn despawn_completion_overlay(
    mut commands: Commands,
    overlays: Query<Entity, With<CompletionOverlay>>,
) {
    for overlay in &overlays {
        commands.entity(overlay).despawn();
    }
}

#[cfg(test)]
mod tests {
    use bevy::{prelude::*, state::app::StatesPlugin};

    use super::{CompletionOverlay, GoalPlugin};
    use crate::{
        model::{LevelId, PlayerId, PlayerIdentity, StableObjectId},
        player::PlayerBody,
        state::{GameFlowPlugin, GameState},
        world::{
            level::{LevelObject, WorldRect},
            lifecycle::AuthoredLevelObject,
        },
    };

    fn test_app() -> App {
        let mut app = App::new();
        app.add_plugins(StatesPlugin)
            .add_plugins(GameFlowPlugin)
            .add_plugins(GoalPlugin);
        app.update();

        let bounds = WorldRect {
            min: Vec2::new(0.0, 0.0),
            max: Vec2::new(100.0, 100.0),
        };
        app.world_mut()
            .spawn(AuthoredLevelObject(LevelObject::Goal {
                id: StableObjectId::new(LevelId::new(1), 1),
                bounds,
            }));
        app.world_mut().spawn((
            PlayerIdentity::for_player(PlayerId::One),
            PlayerBody {
                half_extents: Vec2::splat(10.0),
            },
            Transform::from_xyz(50.0, 50.0, 0.0),
        ));
        app.world_mut().spawn((
            PlayerIdentity::for_player(PlayerId::Two),
            PlayerBody {
                half_extents: Vec2::splat(10.0),
            },
            Transform::from_xyz(150.0, 50.0, 0.0),
        ));
        app
    }

    fn enter_playing(app: &mut App) {
        GameState::Lobby.request_transition(
            GameState::Loading,
            &mut app.world_mut().resource_mut::<NextState<GameState>>(),
        );
        app.update();
        GameState::Loading.request_transition(
            GameState::Playing,
            &mut app.world_mut().resource_mut::<NextState<GameState>>(),
        );
        app.update();
    }

    fn set_position(app: &mut App, player: PlayerId, position: Vec2) {
        let mut query = app.world_mut().query::<(&PlayerIdentity, &mut Transform)>();
        for (identity, mut transform) in query.iter_mut(app.world_mut()) {
            if identity.player_id() == player {
                transform.translation = position.extend(0.0);
            }
        }
    }

    fn completion_overlays(app: &mut App) -> usize {
        let mut query = app
            .world_mut()
            .query_filtered::<Entity, With<CompletionOverlay>>();
        query.iter(app.world()).count()
    }

    #[test]
    fn sequential_nonoverlapping_visits_do_not_complete_but_simultaneous_overlap_completes_once() {
        let mut app = test_app();
        enter_playing(&mut app);

        assert_eq!(
            *app.world().resource::<State<GameState>>().get(),
            GameState::Playing
        );

        set_position(&mut app, PlayerId::One, Vec2::new(50.0, 50.0));
        set_position(&mut app, PlayerId::Two, Vec2::new(150.0, 50.0));
        app.update();
        set_position(&mut app, PlayerId::One, Vec2::new(150.0, 50.0));
        set_position(&mut app, PlayerId::Two, Vec2::new(50.0, 50.0));
        app.update();
        assert_eq!(
            *app.world().resource::<State<GameState>>().get(),
            GameState::Playing
        );
        assert_eq!(completion_overlays(&mut app), 0);

        set_position(&mut app, PlayerId::One, Vec2::new(50.0, 50.0));
        set_position(&mut app, PlayerId::Two, Vec2::new(50.0, 50.0));
        app.update();
        app.update();
        assert_eq!(
            *app.world().resource::<State<GameState>>().get(),
            GameState::Complete
        );
        assert_eq!(completion_overlays(&mut app), 1);

        app.update();
        assert_eq!(completion_overlays(&mut app), 1);
    }

    #[test]
    fn touching_goal_edge_without_overlap_does_not_count() {
        let bounds = WorldRect {
            min: Vec2::ZERO,
            max: Vec2::splat(100.0),
        };
        assert!(!super::overlaps_goal(
            Vec2::new(-10.0, 50.0),
            Vec2::splat(10.0),
            bounds,
        ));
        assert!(super::overlaps_goal(
            Vec2::new(-9.0, 50.0),
            Vec2::splat(10.0),
            bounds,
        ));
    }
}
