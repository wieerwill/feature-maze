use bevy::prelude::*;

use crate::{model::StableObjectId, world::level::WorldRect};

pub(crate) const RED_DOOR_IMAGE: &str = "tilesets/doors/door-red-closed.png";
pub(crate) const BLUE_DOOR_IMAGE: &str = "tilesets/doors/door-blue-closed.png";
pub(crate) const BUTTON_UNPRESSED_IMAGE: &str = "tilesets/doors/button-unpressed.png";
pub(crate) const BUTTON_PRESSED_IMAGE: &str = "tilesets/doors/button-pressed.png";

#[derive(Component, Clone, Debug)]
pub(crate) struct RuntimeDoor {
    pub id: StableObjectId,
    pub bounds: WorldRect,
    pub is_open: bool,
    pub closed_image: Handle<Image>,
}

#[derive(Component, Clone, Debug)]
pub(crate) struct RuntimeButton {
    pub id: StableObjectId,
    pub door_id: StableObjectId,
    pub bounds: WorldRect,
    pub is_pressed: bool,
    pub unpressed_image: Handle<Image>,
    pub pressed_image: Handle<Image>,
}
