use bevy::prelude::*;

use crate::{
    level_timer::RunTimer,
    model::{PlayerId, PlayerIdentity},
    player::PlayerBody,
    state::{GameState, GameplaySet},
    world::{
        level::LevelObject,
        lifecycle::{AuthoredLevelObject, LevelLifecycleConfig},
    },
};

#[derive(Component)]
struct CompletionOverlay;

pub struct GoalPlugin;

#[derive(Message)]
pub(crate) struct GoalReached;

impl Plugin for GoalPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<GoalReached>()
            .add_systems(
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
    mut reached: MessageWriter<GoalReached>,
    goals: Query<&AuthoredLevelObject>,
    players: Query<(&PlayerIdentity, &PlayerBody, &Transform)>,
    mut config: ResMut<LevelLifecycleConfig>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    let mut goals: Vec<_> = goals
        .iter()
        .filter_map(|object| match &object.0 {
            LevelObject::Goal {
                id,
                bounds,
                destination,
            } => Some((*id, *bounds, destination.as_deref())),
            _ => None,
        })
        .collect();
    goals.sort_by_key(|(id, _, _)| *id);

    for (_, bounds, destination) in goals {
        let mut inside = [false; 2];
        for (identity, body, transform) in &players {
            let index = match identity.player_id() {
                PlayerId::One => 0,
                PlayerId::Two => 1,
            };
            inside[index] |=
                overlaps_goal(transform.translation.truncate(), body.half_extents, bounds);
        }

        if !inside.into_iter().all(|is_inside| is_inside) {
            continue;
        }
        reached.write(GoalReached);
        if let Some(destination) = destination {
            config.select_destination(destination);
            GameState::Playing.request_transition(GameState::Loading, &mut next_state);
        } else {
            GameState::Playing.request_transition(GameState::Complete, &mut next_state);
        }
        return;
    }
}

fn overlaps_goal(center: Vec2, half_extents: Vec2, bounds: crate::world::level::WorldRect) -> bool {
    center.x + half_extents.x > bounds.min.x
        && center.x - half_extents.x < bounds.max.x
        && center.y + half_extents.y > bounds.min.y
        && center.y - half_extents.y < bounds.max.y
}

fn spawn_completion_overlay(mut commands: Commands, run: Res<RunTimer>) {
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
                Text::new(crate::ui::format_total(run.elapsed.as_secs())),
                TextFont::from_font_size(30.0),
                TextColor(Color::srgb(0.96, 0.96, 0.9)),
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
            lifecycle::{AuthoredLevelObject, LevelLifecycleConfig},
        },
    };

    fn test_app(goal_destinations: &[(u32, Option<&str>)]) -> App {
        let mut app = App::new();
        app.add_plugins(StatesPlugin)
            .add_plugins(GameFlowPlugin)
            .add_plugins(GoalPlugin)
            .init_resource::<super::RunTimer>()
            .insert_resource(LevelLifecycleConfig::default());
        app.update();

        let bounds = WorldRect {
            min: Vec2::new(0.0, 0.0),
            max: Vec2::new(100.0, 100.0),
        };
        for (object_id, destination) in goal_destinations {
            app.world_mut()
                .spawn(AuthoredLevelObject(LevelObject::Goal {
                    id: StableObjectId::new(LevelId::new(1), *object_id),
                    bounds,
                    destination: destination.map(str::to_string),
                }));
        }
        app.update();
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

    fn goals_reached(app: &App) -> usize {
        app.world().resource::<Messages<super::GoalReached>>().len()
    }

    fn completion_overlays(app: &mut App) -> usize {
        let mut query = app
            .world_mut()
            .query_filtered::<Entity, With<CompletionOverlay>>();
        query.iter(app.world()).count()
    }

    #[test]
    fn sequential_nonoverlapping_visits_do_not_complete_but_simultaneous_overlap_completes_once() {
        let mut app = test_app(&[(1, None)]);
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

        assert_eq!(goals_reached(&app), 0);
        app.world_mut().resource_mut::<super::RunTimer>().elapsed =
            std::time::Duration::from_millis(75499);
        set_position(&mut app, PlayerId::One, Vec2::new(50.0, 50.0));
        set_position(&mut app, PlayerId::Two, Vec2::new(50.0, 50.0));
        app.update();
        app.update();
        assert_eq!(
            *app.world().resource::<State<GameState>>().get(),
            GameState::Complete
        );
        assert_eq!(completion_overlays(&mut app), 1);
        assert_eq!(goals_reached(&app), 1);
        assert!(
            app.world_mut()
                .query::<&Text>()
                .iter(app.world())
                .any(|text| text.0 == "TOTAL 1:15")
        );

        app.update();
        assert_eq!(completion_overlays(&mut app), 1);
    }

    #[test]
    fn simultaneous_overlap_loads_the_reached_goals_sibling_destination() {
        let mut app = test_app(&[(1, Some("level-002.tmx"))]);
        enter_playing(&mut app);

        set_position(&mut app, PlayerId::Two, Vec2::new(50.0, 50.0));
        app.update();
        app.update();

        assert_eq!(
            *app.world().resource::<State<GameState>>().get(),
            GameState::Loading
        );
        assert_eq!(goals_reached(&app), 1);
        let config = app.world().resource::<LevelLifecycleConfig>();
        assert_eq!(config.definition_path, "assets/levels/level-002.tmx");
        assert_eq!(config.asset_path, "levels/level-002.tmx");
        assert_eq!(completion_overlays(&mut app), 0);
    }

    #[test]
    fn overlapping_goals_choose_destination_by_stable_object_id() {
        let mut app = test_app(&[(9, Some("level-002.tmx")), (3, Some("level-003.tmx"))]);
        enter_playing(&mut app);

        set_position(&mut app, PlayerId::Two, Vec2::new(50.0, 50.0));
        app.update();

        assert_eq!(goals_reached(&app), 1);
        let config = app.world().resource::<LevelLifecycleConfig>();
        assert_eq!(config.definition_path, "assets/levels/level-003.tmx");
        assert_eq!(config.asset_path, "levels/level-003.tmx");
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
