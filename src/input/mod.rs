mod actions;
mod devices;
mod lobby;
mod mapping;
mod menu;
mod movement;
mod pause;
mod run_menu;
#[cfg(test)]
pub(crate) mod test_support;
mod victory;

use bevy::ecs::schedule::IntoScheduleConfigs;

pub use actions::{ActionEdge, SemanticAction, SemanticActionBuffer};
pub(crate) use lobby::CreditsOpen;
pub use lobby::{DeviceBinding, LobbyAssignments, LobbyMode};
pub use mapping::{InputGate, InputMappings, MappedMovementIntent, MovementTransform};
pub(crate) use menu::{MenuActivated, MenuCommand};
pub use movement::RawMovementIntent;
pub(crate) use run_menu::RunReadiness;
pub(crate) use victory::{NAME_BACKSPACE, NAME_KEY_COLUMNS, NAME_KEYS};

pub struct LobbyPlugin;

impl bevy::prelude::Plugin for LobbyPlugin {
    /// Shares device assignments across the lobby, gameplay, pause and victory menus.
    fn build(&self, app: &mut bevy::prelude::App) {
        devices::input_plugin(app);
        menu::input_plugin(app);
        movement::input_plugin(app);
        actions::input_plugin(app);
        mapping::input_plugin(app);
        run_menu::input_plugin(app);
        victory::input_plugin(app);
        app.add_plugins(pause::PausePlugin);
        app.init_resource::<LobbyAssignments>()
            .init_resource::<CreditsOpen>()
            .add_message::<MenuCommand>()
            .add_systems(
                bevy::prelude::Update,
                lobby::read_lobby_input
                    .run_if(bevy::prelude::in_state(crate::state::GameState::Lobby)),
            );
    }
}
