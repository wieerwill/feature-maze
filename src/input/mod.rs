mod actions;
mod lobby;
mod mapping;
mod movement;
mod pause;

use bevy::ecs::schedule::IntoScheduleConfigs;

pub use actions::{ActionEdge, SemanticAction, SemanticActionBuffer};
pub use lobby::{DeviceBinding, LobbyAssignments, LobbyMode};
pub use mapping::{
    ActionBindingMapping, InputGate, InputMappings, MappedMovementIntent, MovementTransform,
};
pub use movement::RawMovementIntent;

pub struct LobbyPlugin;

impl bevy::prelude::Plugin for LobbyPlugin {
    fn build(&self, app: &mut bevy::prelude::App) {
        movement::input_plugin(app);
        actions::input_plugin(app);
        mapping::input_plugin(app);
        app.add_plugins(pause::PausePlugin);
        app.init_resource::<LobbyAssignments>()
            .add_systems(bevy::prelude::Startup, lobby::spawn_lobby_status)
            .add_systems(
                bevy::prelude::Update,
                (lobby::read_lobby_input, lobby::update_lobby_status)
                    .run_if(bevy::prelude::in_state(crate::state::GameState::Lobby)),
            );
    }
}
