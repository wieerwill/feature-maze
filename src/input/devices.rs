use bevy::{ecs::system::SystemParam, prelude::*};
use bevy_enhanced_input::prelude::*;

use super::{DeviceBinding, LobbyAssignments};
use crate::model::{GameTuning, PlayerId};

/// One context entity per character. Its actions are rebuilt whenever the lobby
/// assigns, replaces or removes that player's device.
#[derive(Component, Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct PlayerControls {
    player: PlayerId,
    bound: Option<DeviceBinding>,
}

/// One context entity per connected gamepad. It only exists so that a fresh
/// press on a specific gamepad can be traced back to that gamepad entity.
#[derive(Component, Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct GamepadJoinPad(Entity);

#[derive(InputAction)]
#[action_output(Vec2)]
pub(super) struct MoveAxes;

#[derive(InputAction)]
#[action_output(Vec2)]
pub(super) struct MoveDpad;

#[derive(InputAction)]
#[action_output(bool)]
pub(super) struct CastButton;

#[derive(InputAction)]
#[action_output(bool)]
pub(super) struct JoinButton;

pub(super) fn input_plugin(app: &mut App) {
    app.add_plugins(EnhancedInputPlugin)
        .insert_resource(ActionSources {
            mouse_buttons: false,
            mouse_motion: false,
            mouse_wheel: false,
            ..default()
        })
        .add_input_context::<PlayerControls>()
        .add_input_context::<GamepadJoinPad>()
        .add_observer(spawn_gamepad_join_pad)
        .add_observer(handle_gamepad_removal)
        .add_systems(Startup, spawn_player_controls)
        .add_systems(Update, rebuild_changed_player_bindings);
}

fn spawn_player_controls(mut commands: Commands) {
    for player in PlayerId::ALL {
        commands.spawn((
            Name::new(format!("{player:?} controls")),
            PlayerControls {
                player,
                bound: None,
            },
            GamepadDevice::None,
        ));
    }
}

pub(super) fn rebuild_changed_player_bindings(
    mut commands: Commands,
    assignments: Res<LobbyAssignments>,
    tuning: Res<GameTuning>,
    mut players: Query<(Entity, &mut PlayerControls)>,
) {
    for (context, mut controls) in &mut players {
        let binding = assignments.binding(controls.player);
        if controls.bound == binding {
            continue;
        }
        controls.bound = binding;
        commands
            .entity(context)
            .despawn_related::<Actions<PlayerControls>>();
        commands.entity(context).insert(match binding {
            Some(DeviceBinding::Gamepad(gamepad)) => GamepadDevice::Single(gamepad),
            _ => GamepadDevice::None,
        });
        if let Some(binding) = binding {
            let dead_zone = DeadZone {
                lower_threshold: tuning.input_deadzone,
                ..default()
            };
            spawn_actions(&mut commands, context, binding, dead_zone);
        }
    }
}

fn spawn_actions(
    commands: &mut Commands,
    context: Entity,
    binding: DeviceBinding,
    dead_zone: DeadZone,
) {
    match binding {
        DeviceBinding::KeyboardWASD => {
            let movement = spawn_move_action::<MoveAxes>(commands, context, dead_zone);
            spawn_directional_bindings(
                commands,
                movement,
                [KeyCode::KeyW, KeyCode::KeyD, KeyCode::KeyS, KeyCode::KeyA],
            );
            spawn_cast_action(commands, context, KeyCode::KeyF);
        }
        DeviceBinding::KeyboardArrows => {
            let movement = spawn_move_action::<MoveAxes>(commands, context, dead_zone);
            spawn_directional_bindings(
                commands,
                movement,
                [
                    KeyCode::ArrowUp,
                    KeyCode::ArrowRight,
                    KeyCode::ArrowDown,
                    KeyCode::ArrowLeft,
                ],
            );
            spawn_cast_action(commands, context, KeyCode::KeyK);
        }
        DeviceBinding::Gamepad(_) => {
            let stick = spawn_move_action::<MoveAxes>(commands, context, dead_zone);
            commands.spawn((BindingOf(stick), Binding::from(GamepadAxis::LeftStickX)));
            commands.spawn((
                BindingOf(stick),
                Binding::from(GamepadAxis::LeftStickY),
                SwizzleAxis::YXZ,
            ));
            let dpad = spawn_move_action::<MoveDpad>(commands, context, dead_zone);
            spawn_directional_bindings(
                commands,
                dpad,
                [
                    GamepadButton::DPadUp,
                    GamepadButton::DPadRight,
                    GamepadButton::DPadDown,
                    GamepadButton::DPadLeft,
                ],
            );
            spawn_cast_action(commands, context, GamepadButton::South);
        }
    }
}

fn spawn_move_action<A: InputAction>(
    commands: &mut Commands,
    context: Entity,
    dead_zone: DeadZone,
) -> Entity {
    commands
        .spawn((
            ActionOf::<PlayerControls>::new(context),
            Action::<A>::new(),
            dead_zone,
        ))
        .id()
}

fn spawn_cast_action(commands: &mut Commands, context: Entity, input: impl Into<Binding>) {
    let cast = commands
        .spawn((
            ActionOf::<PlayerControls>::new(context),
            Action::<CastButton>::new(),
        ))
        .id();
    commands.spawn((BindingOf(cast), input.into()));
}

/// Binds four inputs, ordered north, east, south, west, to a 2D action.
fn spawn_directional_bindings(
    commands: &mut Commands,
    action: Entity,
    [north, east, south, west]: [impl Into<Binding>; 4],
) {
    commands.spawn((BindingOf(action), east.into()));
    commands.spawn((BindingOf(action), west.into(), Negate::all()));
    commands.spawn((BindingOf(action), north.into(), SwizzleAxis::YXZ));
    commands.spawn((
        BindingOf(action),
        south.into(),
        Negate::all(),
        SwizzleAxis::YXZ,
    ));
}

fn spawn_gamepad_join_pad(connected: On<Add<Gamepad>>, mut commands: Commands) {
    let gamepad = connected.entity;
    let pad = commands
        .spawn((
            Name::new("Gamepad join pad"),
            GamepadJoinPad(gamepad),
            GamepadDevice::Single(gamepad),
        ))
        .id();
    let join = commands
        .spawn((
            ActionOf::<GamepadJoinPad>::new(pad),
            Action::<JoinButton>::new(),
        ))
        .id();
    commands.spawn((BindingOf(join), Binding::from(GamepadButton::South)));
}

fn handle_gamepad_removal(
    disconnected: On<Remove<Gamepad>>,
    mut commands: Commands,
    pads: Query<(Entity, &GamepadJoinPad)>,
    mut assignments: ResMut<LobbyAssignments>,
) {
    // Keep the slot vacant even if the device disappears while a level loads.
    assignments.unbind_gamepad(disconnected.entity);
    for (pad, join_pad) in &pads {
        if join_pad.0 == disconnected.entity {
            commands.entity(pad).despawn();
        }
    }
}

/// Stick wins over D-pad so a held direction on both never doubles the input.
pub(super) fn combine_gamepad_movement(stick: Vec2, dpad: Vec2) -> Vec2 {
    if stick != Vec2::ZERO { stick } else { dpad }
}

/// Reads the semantic state of every player's actions, independent of device.
#[derive(SystemParam)]
pub(super) struct PlayerActions<'w, 's> {
    contexts: Query<'w, 's, &'static PlayerControls>,
    sticks: Query<'w, 's, (&'static Action<MoveAxes>, &'static ActionOf<PlayerControls>)>,
    dpads: Query<'w, 's, (&'static Action<MoveDpad>, &'static ActionOf<PlayerControls>)>,
    casts: Query<
        'w,
        's,
        (
            &'static Action<CastButton>,
            &'static ActionEvents,
            &'static ActionOf<PlayerControls>,
        ),
    >,
}

impl PlayerActions<'_, '_> {
    fn owns(&self, context: &ActionOf<PlayerControls>, player: PlayerId) -> bool {
        self.contexts
            .get(**context)
            .is_ok_and(|controls| controls.player == player)
    }

    pub(super) fn movement(&self, player: PlayerId) -> Vec2 {
        let read = |value: Option<Vec2>| value.unwrap_or(Vec2::ZERO);
        let stick = read(
            self.sticks
                .iter()
                .find(|(_, context)| self.owns(context, player))
                .map(|(action, _)| **action),
        );
        let dpad = read(
            self.dpads
                .iter()
                .find(|(_, context)| self.owns(context, player))
                .map(|(action, _)| **action),
        );
        combine_gamepad_movement(stick, dpad)
    }

    pub(super) fn cast_held(&self, player: PlayerId) -> bool {
        self.casts
            .iter()
            .any(|(action, _, context)| **action && self.owns(context, player))
    }

    /// True only on the evaluation where the press began.
    pub(super) fn cast_started(&self, player: PlayerId) -> bool {
        self.casts.iter().any(|(_, events, context)| {
            events.contains(ActionEvents::START) && self.owns(context, player)
        })
    }

    pub(super) fn is_neutral(&self, player: PlayerId) -> bool {
        self.movement(player) == Vec2::ZERO && !self.cast_held(player)
    }

    pub(super) fn all_neutral(&self) -> bool {
        PlayerId::ALL
            .into_iter()
            .all(|player| self.is_neutral(player))
    }
}

/// Gamepads whose South button went down on the latest input evaluation.
#[derive(SystemParam)]
pub(super) struct GamepadJoinPresses<'w, 's> {
    pads: Query<'w, 's, &'static GamepadJoinPad>,
    presses: Query<
        'w,
        's,
        (&'static ActionEvents, &'static ActionOf<GamepadJoinPad>),
        With<Action<JoinButton>>,
    >,
}

impl GamepadJoinPresses<'_, '_> {
    /// Apply every fresh press in entity order and report whether any slot was filled.
    pub(super) fn apply(&self, assignments: &mut ResMut<LobbyAssignments>) -> bool {
        let mut gamepads: Vec<Entity> = self
            .presses
            .iter()
            .filter(|(events, _)| events.contains(ActionEvents::START))
            .filter_map(|(_, pad)| self.pads.get(**pad).ok())
            .map(|pad| pad.0)
            .collect();
        gamepads.sort();
        let mut joined = false;
        for gamepad in gamepads {
            joined |= assignments.join_gamepad(gamepad);
        }
        joined
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::*;

    use super::{PlayerActions, combine_gamepad_movement};
    use crate::{
        input::{
            DeviceBinding, LobbyAssignments, LobbyMode,
            test_support::{connect_gamepad, input_app, move_stick, set_button},
        },
        model::PlayerId,
    };

    fn read<T>(app: &mut App, read: impl Fn(&PlayerActions) -> T + Send + Sync + 'static) -> T
    where
        T: Send + Sync + 'static,
    {
        let id = app
            .world_mut()
            .register_system(move |actions: PlayerActions| read(&actions));
        app.world_mut().run_system(id).unwrap()
    }

    #[test]
    fn stick_takes_precedence_over_dpad_and_deadzone_filters_drift() {
        assert_eq!(
            combine_gamepad_movement(Vec2::new(0.4, 0.0), Vec2::Y),
            Vec2::new(0.4, 0.0)
        );
        assert_eq!(combine_gamepad_movement(Vec2::ZERO, Vec2::Y), Vec2::Y);
        assert_eq!(combine_gamepad_movement(Vec2::ZERO, Vec2::ZERO), Vec2::ZERO);
    }

    #[test]
    fn gamepad_stick_dpad_and_cast_reach_only_the_bound_player() {
        let mut app = input_app();
        let gamepad = connect_gamepad(&mut app);
        {
            let mut lobby = app.world_mut().resource_mut::<LobbyAssignments>();
            lobby.select_mode(LobbyMode::GamepadAndKeyboard);
            assert!(lobby.join_gamepad(gamepad));
        }
        app.update();
        app.update();

        move_stick(&mut app, gamepad, 0.0, 1.0);
        app.update();
        assert_eq!(
            read(&mut app, |a| a.movement(PlayerId::One)),
            Vec2::Y,
            "full stick deflection up is a unit vector"
        );
        assert_eq!(read(&mut app, |a| a.movement(PlayerId::Two)), Vec2::ZERO);

        move_stick(&mut app, gamepad, 0.1, 0.1);
        app.update();
        assert_eq!(
            read(&mut app, |a| a.movement(PlayerId::One)),
            Vec2::ZERO,
            "stick drift inside the deadzone is ignored"
        );

        set_button(&mut app, gamepad, GamepadButton::DPadRight, 1.0);
        set_button(&mut app, gamepad, GamepadButton::DPadUp, 1.0);
        app.update();
        let diagonal = read(&mut app, |a| a.movement(PlayerId::One));
        assert!((diagonal.length() - 1.0).abs() < 0.001);
        assert!(diagonal.x > 0.0 && diagonal.y > 0.0);

        move_stick(&mut app, gamepad, -1.0, 0.0);
        app.update();
        assert_eq!(
            read(&mut app, |a| a.movement(PlayerId::One)),
            Vec2::NEG_X,
            "stick wins over a held D-pad"
        );

        set_button(&mut app, gamepad, GamepadButton::South, 1.0);
        app.update();
        assert!(read(&mut app, |a| a.cast_started(PlayerId::One)));
        assert!(!read(&mut app, |a| a.cast_started(PlayerId::Two)));
        app.update();
        assert!(!read(&mut app, |a| a.cast_started(PlayerId::One)));
        assert!(read(&mut app, |a| a.cast_held(PlayerId::One)));
        assert!(!read(&mut app, |a| a.is_neutral(PlayerId::One)));
    }

    #[test]
    fn keyboard_players_use_their_own_keys_and_normalize_diagonals() {
        let mut app = input_app();
        app.world_mut()
            .resource_mut::<LobbyAssignments>()
            .select_mode(LobbyMode::TwoKeyboards);
        app.update();
        app.update();

        {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.press(KeyCode::KeyW);
            keys.press(KeyCode::KeyD);
            keys.press(KeyCode::KeyK);
        }
        app.update();
        let witch = read(&mut app, |a| a.movement(PlayerId::One));
        assert!((witch.length() - 1.0).abs() < 0.001);
        assert!(witch.x > 0.0 && witch.y > 0.0);
        assert_eq!(read(&mut app, |a| a.movement(PlayerId::Two)), Vec2::ZERO);
        assert!(!read(&mut app, |a| a.cast_started(PlayerId::One)));
        assert!(read(&mut app, |a| a.cast_started(PlayerId::Two)));

        {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.release(KeyCode::KeyW);
            keys.release(KeyCode::KeyD);
            keys.release(KeyCode::KeyK);
            keys.press(KeyCode::ArrowLeft);
            keys.press(KeyCode::KeyG);
            keys.press(KeyCode::KeyL);
        }
        app.update();
        assert_eq!(read(&mut app, |a| a.movement(PlayerId::One)), Vec2::ZERO);
        assert_eq!(read(&mut app, |a| a.movement(PlayerId::Two)), Vec2::NEG_X);
        assert!(!read(&mut app, |a| a.cast_held(PlayerId::One)));
        assert!(
            !read(&mut app, |a| a.cast_held(PlayerId::Two)),
            "former interact keys no longer do anything"
        );
    }

    #[test]
    fn feature_remap_and_gate_apply_to_gamepad_and_keyboard_alike() {
        use crate::{
            input::{
                InputGate, InputMappings, MappedMovementIntent, MovementTransform,
                SemanticActionBuffer,
            },
            state::GameState,
        };

        let mut app = input_app();
        let gamepad = connect_gamepad(&mut app);
        {
            let mut lobby = app.world_mut().resource_mut::<LobbyAssignments>();
            lobby.select_mode(LobbyMode::GamepadAndKeyboard);
            lobby.join_gamepad(gamepad);
        }
        app.update();
        for state in [GameState::Loading, GameState::Playing] {
            app.world_mut()
                .resource_mut::<NextState<GameState>>()
                .set(state);
            app.update();
            app.update();
        }
        assert!(!app.world().resource::<InputGate>().is_blocked());

        move_stick(&mut app, gamepad, 0.0, 1.0);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::ArrowUp);
        app.update();
        let mapped = |app: &App, player| app.world().resource::<MappedMovementIntent>().get(player);
        assert_eq!(mapped(&app, PlayerId::One), Vec2::Y);
        assert_eq!(mapped(&app, PlayerId::Two), Vec2::Y);

        // A feature remaps both players and gates input until controls are released.
        {
            let world = app.world_mut();
            let mut mappings = world.resource_mut::<InputMappings>();
            mappings.set_movement(PlayerId::One, MovementTransform::Rotate180);
            mappings.set_movement(PlayerId::Two, MovementTransform::Rotate180);
            set_button(&mut app, gamepad, GamepadButton::South, 1.0);
        }
        app.update();
        assert!(app.world().resource::<InputGate>().is_blocked());
        assert_eq!(mapped(&app, PlayerId::One), Vec2::ZERO);
        assert!(
            app.world_mut()
                .resource_mut::<SemanticActionBuffer>()
                .take_pending()
                .is_empty(),
            "cast pressed while gated is discarded"
        );

        move_stick(&mut app, gamepad, 0.0, 0.0);
        set_button(&mut app, gamepad, GamepadButton::South, 0.0);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .release(KeyCode::ArrowUp);
        app.update();
        app.update();
        assert!(!app.world().resource::<InputGate>().is_blocked());

        move_stick(&mut app, gamepad, 0.0, 1.0);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::ArrowUp);
        app.update();
        assert_eq!(mapped(&app, PlayerId::One), Vec2::NEG_Y);
        assert_eq!(mapped(&app, PlayerId::Two), Vec2::NEG_Y);
    }

    #[test]
    fn south_press_on_a_gamepad_joins_that_gamepad_in_the_lobby() {
        let mut app = input_app();
        let first = connect_gamepad(&mut app);
        let second = connect_gamepad(&mut app);
        app.world_mut()
            .resource_mut::<LobbyAssignments>()
            .select_mode(LobbyMode::TwoGamepads);
        app.update();

        set_button(&mut app, second, GamepadButton::South, 1.0);
        app.update();
        app.update();
        {
            let lobby = app.world().resource::<LobbyAssignments>();
            assert_eq!(
                lobby.binding(PlayerId::One),
                Some(DeviceBinding::Gamepad(second))
            );
            assert_eq!(lobby.binding(PlayerId::Two), None);
        }

        set_button(&mut app, first, GamepadButton::South, 1.0);
        app.update();
        app.update();
        let lobby = app.world().resource::<LobbyAssignments>();
        assert_eq!(
            lobby.binding(PlayerId::Two),
            Some(DeviceBinding::Gamepad(first))
        );
        assert!(lobby.is_ready());
    }

    #[test]
    fn rebinding_replaces_the_previous_device_actions() {
        let mut app = input_app();
        app.world_mut()
            .resource_mut::<LobbyAssignments>()
            .select_mode(LobbyMode::TwoKeyboards);
        app.update();
        app.update();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyW);
        app.update();
        assert_ne!(read(&mut app, |a| a.movement(PlayerId::One)), Vec2::ZERO);

        let gamepad = connect_gamepad(&mut app);
        {
            let mut lobby = app.world_mut().resource_mut::<LobbyAssignments>();
            lobby.select_mode(LobbyMode::GamepadAndKeyboard);
            lobby.join_gamepad(gamepad);
            assert_eq!(
                lobby.binding(PlayerId::One),
                Some(DeviceBinding::Gamepad(gamepad))
            );
        }
        app.update();
        app.update();
        assert_eq!(
            read(&mut app, |a| a.movement(PlayerId::One)),
            Vec2::ZERO,
            "WASD no longer drives the Witch once a gamepad owns that slot"
        );
        assert!(read(&mut app, |a| a.is_neutral(PlayerId::One)));
    }
}
