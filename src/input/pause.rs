use bevy::{
    app::AppExit,
    ecs::system::SystemParam,
    input::{
        ButtonState,
        gamepad::{GamepadButtonStateChangedEvent, GamepadConnectionEvent},
    },
    prelude::*,
    time::Virtual,
};

use super::{
    LobbyAssignments, MappedMovementIntent, RawMovementIntent, SemanticActionBuffer,
    mapping::{InputGate, controls_are_neutral},
};
use crate::{
    model::{GameTuning, PlayerId},
    state::{GameState, GameplaySet},
};

#[derive(Resource, Default)]
struct PauseSession {
    missing_slots: [bool; 2],
    had_disconnect: bool,
}

#[derive(Component)]
struct PauseOverlay;

#[derive(Component)]
struct PauseOverlayText;

#[derive(SystemParam)]
struct PauseControls<'w> {
    assignments: ResMut<'w, LobbyAssignments>,
    session: ResMut<'w, PauseSession>,
    raw: ResMut<'w, RawMovementIntent>,
    mapped: ResMut<'w, MappedMovementIntent>,
    actions: ResMut<'w, SemanticActionBuffer>,
    gate: ResMut<'w, InputGate>,
}

#[derive(SystemParam)]
struct PauseExitInput<'w> {
    keyboard: Res<'w, ButtonInput<KeyCode>>,
    app_exit: MessageWriter<'w, AppExit>,
}

pub(super) struct PausePlugin;

impl Plugin for PausePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PauseSession>()
            .add_systems(
                Update,
                handle_playing_input
                    .before(GameplaySet::DeviceSampling)
                    .run_if(in_state(GameState::Playing)),
            )
            .add_systems(
                Update,
                (handle_paused_input, update_pause_overlay).run_if(in_state(GameState::Paused)),
            )
            .add_systems(
                OnEnter(GameState::Paused),
                (pause_virtual_time, spawn_pause_overlay),
            )
            .add_systems(
                OnExit(GameState::Paused),
                (resume_virtual_time, clear_pause_overlay),
            );
    }
}

fn handle_playing_input(
    mut connections: MessageReader<GamepadConnectionEvent>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<GameState>>,
    mut controls: PauseControls,
) {
    let disconnected = connections
        .read()
        .filter(|event| event.disconnected())
        .any(|event| {
            record_disconnect(
                event.gamepad,
                &mut controls.assignments,
                &mut controls.session,
            )
        });
    let manual_pause = keyboard.just_pressed(KeyCode::Escape);
    if disconnected || manual_pause {
        clear_gameplay_input(
            &mut controls.raw,
            &mut controls.mapped,
            &mut controls.actions,
            &mut controls.gate,
        );
        GameState::Playing.request_transition(GameState::Paused, &mut next_state);
    }
}

fn record_disconnect(
    gamepad: Entity,
    assignments: &mut LobbyAssignments,
    session: &mut PauseSession,
) -> bool {
    let Some(player) = assignments.unbind_gamepad(gamepad) else {
        return false;
    };
    session.missing_slots[player_index(player)] = true;
    session.had_disconnect = true;
    true
}

fn handle_paused_input(
    mut exit_input: PauseExitInput,
    mut connections: MessageReader<GamepadConnectionEvent>,
    mut gamepad_buttons: MessageReader<GamepadButtonStateChangedEvent>,
    gamepads: Query<&Gamepad>,
    mut controls: PauseControls,
    tuning: Res<GameTuning>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if exit_input.keyboard.just_pressed(KeyCode::Escape) {
        exit_input.app_exit.write(AppExit::Success);
        return;
    }

    for event in connections.read().filter(|event| event.disconnected()) {
        record_disconnect(
            event.gamepad,
            &mut controls.assignments,
            &mut controls.session,
        );
    }

    let mut joined_this_frame = false;
    for event in gamepad_buttons.read() {
        if event.button != GamepadButton::South || event.state != ButtonState::Pressed {
            continue;
        }
        let Some(player) = PlayerId::ALL
            .into_iter()
            .find(|player| controls.session.missing_slots[player_index(*player)])
        else {
            continue;
        };
        if controls.assignments.rejoin_gamepad(player, event.entity) {
            controls.session.missing_slots[player_index(player)] = false;
            joined_this_frame = true;
        }
    }

    let controls_neutral = controls_are_neutral(
        &controls.assignments,
        &gamepads,
        &exit_input.keyboard,
        tuning.input_deadzone,
    );
    let resume_pressed = exit_input.keyboard.just_pressed(KeyCode::Space);
    if can_resume(
        &controls.session,
        controls_neutral,
        resume_pressed,
        joined_this_frame,
    ) {
        clear_gameplay_input(
            &mut controls.raw,
            &mut controls.mapped,
            &mut controls.actions,
            &mut controls.gate,
        );
        GameState::Paused.request_transition(GameState::Playing, &mut next_state);
    }
}

fn can_resume(
    session: &PauseSession,
    controls_neutral: bool,
    resume_pressed: bool,
    joined_this_frame: bool,
) -> bool {
    session.missing_slots.iter().all(|missing| !missing)
        && controls_neutral
        && resume_pressed
        && !joined_this_frame
}

fn clear_gameplay_input(
    raw: &mut RawMovementIntent,
    mapped: &mut MappedMovementIntent,
    actions: &mut SemanticActionBuffer,
    gate: &mut InputGate,
) {
    raw.clear();
    mapped.clear();
    actions.clear();
    gate.block_until_neutral();
}

fn pause_virtual_time(mut time: ResMut<Time<Virtual>>) {
    set_virtual_time_paused(&mut time, true);
}

fn resume_virtual_time(mut time: ResMut<Time<Virtual>>) {
    set_virtual_time_paused(&mut time, false);
}

fn set_virtual_time_paused(time: &mut Time<Virtual>, paused: bool) {
    if paused {
        time.pause();
    } else {
        time.unpause();
    }
}

fn spawn_pause_overlay(mut commands: Commands, session: Res<PauseSession>) {
    commands.spawn((
        PauseOverlay,
        PauseOverlayText,
        Text::new(pause_message(&session)),
        Node {
            position_type: PositionType::Absolute,
            left: px(24),
            top: px(24),
            ..default()
        },
    ));
}

fn update_pause_overlay(
    session: Res<PauseSession>,
    mut texts: Query<&mut Text, With<PauseOverlayText>>,
) {
    if !session.is_changed() {
        return;
    }
    for mut text in &mut texts {
        *text = Text::new(pause_message(&session));
    }
}

fn pause_message(session: &PauseSession) -> &'static str {
    if session.missing_slots.iter().any(|missing| *missing) {
        "Gamepad disconnected. Press South on a gamepad to join, or Escape to quit."
    } else if session.had_disconnect {
        "Gamepad rejoined. Release controls, then press Space to resume or Escape to quit."
    } else {
        "Paused. Release player controls, then press Space to resume or Escape to quit."
    }
}

fn clear_pause_overlay(
    mut commands: Commands,
    overlays: Query<Entity, With<PauseOverlay>>,
    mut session: ResMut<PauseSession>,
) {
    for overlay in &overlays {
        commands.entity(overlay).despawn();
    }
    *session = PauseSession::default();
}

fn player_index(player: PlayerId) -> usize {
    match player {
        PlayerId::One => 0,
        PlayerId::Two => 1,
    }
}

#[cfg(test)]
mod tests {
    use bevy::app::AppExit;
    use bevy::ecs::system::RunSystemOnce;
    use bevy::input::gamepad::{
        GamepadButtonStateChangedEvent, GamepadConnection, GamepadConnectionEvent,
    };
    use bevy::prelude::*;

    use super::{
        PauseSession, can_resume, handle_paused_input, handle_playing_input, pause_message,
        record_disconnect, set_virtual_time_paused,
    };
    use crate::{
        input::{
            ActionEdge, LobbyAssignments, LobbyMode, MappedMovementIntent, RawMovementIntent,
            SemanticAction, SemanticActionBuffer, mapping::InputGate,
        },
        model::{GameTuning, PlayerId},
        state::GameState,
    };

    fn paused_input_app() -> App {
        let mut app = App::new();
        app.insert_resource(ButtonInput::<KeyCode>::default())
            .insert_resource(LobbyAssignments::default())
            .insert_resource(PauseSession::default())
            .insert_resource(RawMovementIntent::default())
            .insert_resource(MappedMovementIntent::default())
            .insert_resource(SemanticActionBuffer::default())
            .insert_resource(InputGate::default())
            .insert_resource(GameTuning::default())
            .insert_resource(NextState::<GameState>::default())
            .add_message::<GamepadConnectionEvent>()
            .add_message::<GamepadButtonStateChangedEvent>()
            .add_systems(Update, handle_paused_input);
        app
    }

    #[test]
    fn disconnect_unbinds_the_original_slot_and_requires_explicit_rejoin() {
        let mut world = World::new();
        let lost = world.spawn_empty().id();
        let partner = world.spawn_empty().id();
        let mut assignments = LobbyAssignments::default();
        assignments.select_mode(LobbyMode::TwoGamepads);
        assert!(assignments.join_gamepad(lost));
        assert!(assignments.join_gamepad(partner));
        let mut session = PauseSession::default();

        assert!(record_disconnect(lost, &mut assignments, &mut session));
        assert_eq!(assignments.binding(PlayerId::One), None);
        assert_eq!(
            assignments.binding(PlayerId::Two),
            Some(crate::input::DeviceBinding::Gamepad(partner))
        );
        assert_eq!(
            pause_message(&session),
            "Gamepad disconnected. Press South on a gamepad to join, or Escape to quit."
        );
    }

    #[test]
    fn escape_while_paused_requests_app_exit() {
        let mut app = paused_input_app();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Escape);

        app.update();

        assert_eq!(app.should_exit(), Some(AppExit::Success));
    }

    #[test]
    fn manual_pause_prompt_explains_resume_and_quit() {
        assert_eq!(
            pause_message(&PauseSession::default()),
            "Paused. Release player controls, then press Space to resume or Escape to quit."
        );
    }

    #[test]
    fn space_resumes_from_pause_when_controls_are_neutral() {
        let mut app = paused_input_app();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Space);

        app.update();

        assert!(matches!(
            *app.world().resource::<NextState<GameState>>(),
            NextState::Pending(GameState::Playing)
        ));
    }

    #[test]
    fn gamepad_disconnect_pauses_and_clears_movement_and_cast_intents() {
        let mut world = World::new();
        let lost = world.spawn_empty().id();
        let partner = world.spawn_empty().id();
        let mut assignments = LobbyAssignments::default();
        assignments.select_mode(LobbyMode::TwoGamepads);
        assert!(assignments.join_gamepad(lost));
        assert!(assignments.join_gamepad(partner));

        let mut raw = RawMovementIntent::default();
        raw.set_for_test(PlayerId::One, Vec2::X);
        let mut mapped = MappedMovementIntent::default();
        mapped.set_for_test(PlayerId::One, Vec2::X);
        let mut actions = SemanticActionBuffer::default();
        actions.push(ActionEdge {
            player: PlayerId::One,
            action: SemanticAction::Cast,
        });
        world.insert_resource(ButtonInput::<KeyCode>::default());
        world.insert_resource(assignments);
        world.insert_resource(PauseSession::default());
        world.insert_resource(NextState::<GameState>::default());
        world.insert_resource(raw);
        world.insert_resource(mapped);
        world.insert_resource(actions);
        world.insert_resource(InputGate::default());
        world.insert_resource(Messages::<GamepadConnectionEvent>::default());
        world
            .resource_mut::<Messages<GamepadConnectionEvent>>()
            .write(GamepadConnectionEvent::new(
                lost,
                GamepadConnection::Disconnected,
            ));

        world.run_system_once(handle_playing_input).unwrap();

        assert!(matches!(
            *world.resource::<NextState<GameState>>(),
            NextState::Pending(GameState::Paused)
        ));
        assert_eq!(
            world.resource::<RawMovementIntent>().get(PlayerId::One),
            Vec2::ZERO
        );
        assert_eq!(
            world.resource::<MappedMovementIntent>().get(PlayerId::One),
            Vec2::ZERO
        );
        assert!(
            world
                .resource_mut::<SemanticActionBuffer>()
                .take_pending()
                .is_empty()
        );
        assert!(world.resource::<InputGate>().is_blocked());
    }

    #[test]
    fn paused_state_stops_virtual_gameplay_time() {
        let mut time = Time::<Virtual>::default();
        assert!(!time.is_paused());
        set_virtual_time_paused(&mut time, true);
        assert!(time.is_paused());
    }

    #[test]
    fn resume_requires_rejoin_neutral_controls_and_a_fresh_confirmation() {
        let session = PauseSession::default();
        assert!(can_resume(&session, true, true, false));
        assert!(!can_resume(&session, false, true, false));
        assert!(!can_resume(&session, true, true, true));

        let waiting = PauseSession {
            missing_slots: [true, false],
            had_disconnect: true,
        };
        assert!(!can_resume(&waiting, true, true, false));
    }
}
