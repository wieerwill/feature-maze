use bevy::{
    input::{
        InputPlugin,
        gamepad::{
            GamepadConnection, GamepadConnectionEvent, RawGamepadAxisChangedEvent,
            RawGamepadButtonChangedEvent, RawGamepadEvent,
        },
    },
    prelude::*,
    state::app::StatesPlugin,
};

use super::LobbyPlugin;
use crate::{model::GameTuning, state::GameFlowPlugin, world::lifecycle::LevelLifecycleConfig};

/// Runs Bevy input headlessly with an in-memory victory board to keep tests off local storage.
pub(crate) fn input_app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin, InputPlugin))
        .add_plugins(GameFlowPlugin)
        .init_resource::<crate::level_timer::RunTimer>()
        .init_resource::<LevelLifecycleConfig>()
        .insert_resource(GameTuning::default())
        .init_resource::<crate::leaderboard::Victory>()
        .add_plugins(LobbyPlugin);
    app.finish();
    app.cleanup();
    app.update();
    app
}

pub(crate) fn connect_gamepad(app: &mut App) -> Entity {
    let gamepad = app.world_mut().spawn_empty().id();
    app.world_mut()
        .resource_mut::<Messages<GamepadConnectionEvent>>()
        .write(GamepadConnectionEvent::new(
            gamepad,
            GamepadConnection::Connected {
                name: "Test gamepad".to_owned(),
                vendor_id: None,
                product_id: None,
            },
        ));
    app.update();
    gamepad
}

pub(super) fn move_stick(app: &mut App, gamepad: Entity, x: f32, y: f32) {
    let mut raw = app.world_mut().resource_mut::<Messages<RawGamepadEvent>>();
    raw.write(RawGamepadEvent::Axis(RawGamepadAxisChangedEvent::new(
        gamepad,
        GamepadAxis::LeftStickX,
        x,
    )));
    raw.write(RawGamepadEvent::Axis(RawGamepadAxisChangedEvent::new(
        gamepad,
        GamepadAxis::LeftStickY,
        y,
    )));
}

pub(super) fn set_button(app: &mut App, gamepad: Entity, button: GamepadButton, value: f32) {
    app.world_mut()
        .resource_mut::<Messages<RawGamepadEvent>>()
        .write(RawGamepadEvent::Button(RawGamepadButtonChangedEvent::new(
            gamepad, button, value,
        )));
}
