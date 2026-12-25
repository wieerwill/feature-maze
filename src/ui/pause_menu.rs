use bevy::{prelude::*, ui::UiSystems, window::PrimaryWindow};

use super::widgets::*;
use crate::{
    input::{MenuCommand, PauseStatus},
    state::GameState,
};

#[derive(Component)]
struct PausePanel;

#[derive(Component)]
struct PauseHint;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(GameState::Paused), spawn_pause_menu)
        .add_systems(
            PostUpdate,
            (update_hint, scale_panel)
                .before(UiSystems::Prepare)
                .run_if(in_state(GameState::Paused)),
        );
}

fn spawn_pause_menu(mut commands: Commands) {
    commands
        .spawn((
            Name::new("Pause menu"),
            DespawnOnExit(GameState::Paused),
            backdrop(),
            ZIndex(200),
        ))
        .with_children(|root| {
            root.spawn((PausePanel, panel())).with_children(|card| {
                card.spawn((
                    column(5.),
                    children![
                        (label("PAUSED", 46., GOLD), TextShadow::default()),
                        (PauseHint, label("", 17., IVORY))
                    ],
                ));
                card.spawn(large_button(
                    MenuCommand::Confirm,
                    "RESUME",
                    "Space  /  Start",
                ));
                card.spawn(large_button(
                    MenuCommand::Restart,
                    "RESTART GAME",
                    "R  /  X",
                ));
                card.spawn(large_button(
                    MenuCommand::ReturnToLobby,
                    "RETURN TO LOBBY",
                    "L  /  B",
                ));
                #[cfg(not(target_arch = "wasm32"))]
                card.spawn(large_button(MenuCommand::Quit, "QUIT", "Esc  /  Select"));
            });
        });
}

fn update_hint(status: Res<PauseStatus>, mut hint: Single<&mut Text, With<PauseHint>>) {
    let message = match *status {
        PauseStatus::WaitingForGamepad => "Gamepad lost. Press A to rejoin.",
        PauseStatus::ReleaseControls => "Release player controls to continue.",
        PauseStatus::Ready => "Both players ready",
    };
    if hint.0 != message {
        hint.0 = message.into();
    }
}

// Only the card scales. The frozen HUD and full-screen backdrop stay in place.
fn scale_panel(
    window: Single<&Window, With<PrimaryWindow>>,
    mut panel: Single<&mut UiTransform, With<PausePanel>>,
) {
    let factor = menu_scale(&window);
    if factor > 0. {
        panel.scale = Vec2::splat(factor);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        input::{
            DeviceBinding, LobbyAssignments,
            test_support::{connect_gamepad, input_app},
        },
        model::PlayerId,
    };
    use bevy::{
        input::gamepad::{GamepadConnection, GamepadConnectionEvent},
        state::app::StatesPlugin,
    };

    #[test]
    fn losing_a_bound_gamepad_opens_the_rejoin_menu_even_across_loading() {
        for state in [GameState::Loading, GameState::Playing] {
            let mut app = input_app();
            plugin(&mut app);
            app.world_mut().spawn((Window::default(), PrimaryWindow));
            let partner = connect_gamepad(&mut app);
            let lost = connect_gamepad(&mut app);
            let spare = connect_gamepad(&mut app);
            let mut assignments = app.world_mut().resource_mut::<LobbyAssignments>();
            assert!(assignments.join_gamepad(partner));
            assert!(assignments.join_gamepad(lost));
            app.world_mut()
                .resource_mut::<NextState<GameState>>()
                .set(state);
            app.update();
            app.world_mut().entity_mut(spare).remove::<Gamepad>();
            app.update();
            app.update();
            assert_eq!(*app.world().resource::<State<GameState>>().get(), state);

            if state == GameState::Loading {
                app.world_mut().write_message(GamepadConnectionEvent::new(
                    lost,
                    GamepadConnection::Disconnected,
                ));
                app.update();
                app.update();
                app.world_mut()
                    .resource_mut::<NextState<GameState>>()
                    .set(GameState::Playing);
            } else {
                app.world_mut().entity_mut(lost).remove::<Gamepad>();
            }
            app.update();
            app.update();
            assert_eq!(
                *app.world().resource::<State<GameState>>().get(),
                GameState::Paused
            );
            assert!(app.world().resource::<Time<Virtual>>().is_paused());
            let assignments = app.world().resource::<LobbyAssignments>();
            assert_eq!(
                assignments.binding(PlayerId::One),
                Some(DeviceBinding::Gamepad(partner))
            );
            assert_eq!(assignments.binding(PlayerId::Two), None);
            let mut hints = app.world_mut().query_filtered::<&Text, With<PauseHint>>();
            assert_eq!(
                hints.single(app.world()).unwrap().0,
                "Gamepad lost. Press A to rejoin."
            );
        }
    }

    #[test]
    fn pause_menu_tracks_readiness_and_is_removed_on_exit() {
        let mut app = App::new();
        app.add_plugins(StatesPlugin)
            .init_state::<GameState>()
            .init_resource::<PauseStatus>()
            .add_plugins(plugin);
        app.world_mut().spawn((Window::default(), PrimaryWindow));
        app.update();
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Paused);
        app.update();
        let mut hints = app.world_mut().query_filtered::<&Text, With<PauseHint>>();
        assert_eq!(
            hints.single(app.world()).unwrap().0,
            "Release player controls to continue."
        );
        app.insert_resource(PauseStatus::Ready);
        app.update();
        assert_eq!(hints.single(app.world()).unwrap().0, "Both players ready");
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Playing);
        app.update();
        assert!(hints.iter(app.world()).next().is_none());
        assert_eq!(
            app.world_mut()
                .query::<&MenuCommand>()
                .iter(app.world())
                .count(),
            0
        );
    }
}
