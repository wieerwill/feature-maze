use std::collections::{BTreeSet, HashSet};

use bevy::prelude::*;

use crate::{
    model::{GameTuning, PlayerId, PlayerIdentity, StableObjectId},
    state::{GameState, GameplaySet},
    world::level::{CollisionGeometry, DoorGeometry, WorldRect},
};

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

pub struct DoorsPlugin;

impl Plugin for DoorsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<InteractionContacts>()
            .add_systems(OnEnter(GameState::Loading), clear_interaction_contacts)
            .add_systems(
                Update,
                trigger_nearby_interactables
                    .in_set(GameplaySet::InteractionsAndTriggerCollection)
                    .run_if(in_state(GameState::Playing)),
            );
    }
}

type RuntimeDoorSprites<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut RuntimeDoor,
        &'static mut Sprite,
        &'static mut Visibility,
    ),
    (With<RuntimeDoor>, Without<RuntimeButton>),
>;
type RuntimeButtonSprites<'w, 's> = Query<
    'w,
    's,
    (&'static mut RuntimeButton, &'static mut Sprite),
    (With<RuntimeButton>, Without<RuntimeDoor>),
>;

/// Buttons each player was within range of on the previous tick, so a
/// toggle fires once on entry instead of every tick while a player stands there.
#[derive(Resource, Default)]
struct InteractionContacts([BTreeSet<StableObjectId>; 2]);

fn clear_interaction_contacts(mut contacts: ResMut<InteractionContacts>) {
    *contacts = InteractionContacts::default();
}

fn trigger_nearby_interactables(
    tuning: Res<GameTuning>,
    players: Query<(&PlayerIdentity, &Transform)>,
    mut geometry: ResMut<CollisionGeometry>,
    mut doors: RuntimeDoorSprites,
    mut buttons: RuntimeButtonSprites,
    mut contacts: ResMut<InteractionContacts>,
) {
    let interaction_range = tuning.interaction_range_tiles * tuning.tile_size_world_units;
    let max_distance_squared = interaction_range * interaction_range;
    let button_data: Vec<_> = buttons
        .iter_mut()
        .map(|(button, _)| (button.id, button.door_id, button.bounds))
        .collect();
    let mut toggled_doors = HashSet::new();
    for player in PlayerId::ALL {
        let slot = match player {
            PlayerId::One => 0,
            PlayerId::Two => 1,
        };
        let Some(position) = players.iter().find_map(|(identity, transform)| {
            (identity.player_id() == player).then_some(transform.translation.truncate())
        }) else {
            contacts.0[slot].clear();
            continue;
        };
        let mut in_range: Vec<_> = button_data
            .iter()
            .filter_map(|(id, door_id, bounds)| {
                (squared_distance_to_bounds(position, *bounds) <= max_distance_squared)
                    .then_some((*id, *door_id))
            })
            .collect();
        in_range.sort_by_key(|(id, _)| *id);
        let current: BTreeSet<_> = in_range.iter().map(|(id, _)| *id).collect();
        let previous = std::mem::replace(&mut contacts.0[slot], current);
        for (_, door_id) in in_range
            .into_iter()
            .filter(|(id, _)| !previous.contains(id))
        {
            if !toggled_doors.insert(door_id) {
                continue;
            }
            let mut changed_door = None;
            for (mut door, mut sprite, mut visibility) in &mut doors {
                if door.id != door_id {
                    continue;
                }
                door.is_open = !door.is_open;
                *visibility = if door.is_open {
                    Visibility::Hidden
                } else {
                    sprite.image = door.closed_image.clone();
                    Visibility::Visible
                };
                changed_door = Some((door.is_open, door.bounds));
                break;
            }
            let Some((is_open, bounds)) = changed_door else {
                continue;
            };
            geometry.doors.retain(|door| door.id != door_id);
            if !is_open {
                geometry.doors.push(DoorGeometry {
                    id: door_id,
                    bounds,
                });
                geometry.doors.sort_by_key(|door| door.id);
            }
            for (mut button, mut sprite) in &mut buttons {
                if button.door_id == door_id {
                    button.is_pressed = is_open;
                    sprite.image = if is_open {
                        button.pressed_image.clone()
                    } else {
                        button.unpressed_image.clone()
                    };
                }
            }
        }
    }
}

fn squared_distance_to_bounds(position: Vec2, bounds: WorldRect) -> f32 {
    let closest = position.clamp(bounds.min, bounds.max);
    position.distance_squared(closest)
}

#[cfg(test)]
mod tests {
    use super::{InteractionContacts, RuntimeButton, RuntimeDoor, trigger_nearby_interactables};
    use crate::{
        model::{GameTuning, LevelId, PlayerId, PlayerIdentity, StableObjectId},
        world::level::{CollisionGeometry, LevelDefinition, LevelObject},
    };
    use bevy::prelude::*;

    /// Far from every fixture object so spawning never triggers an interactable.
    const PARKED_POSITION: Vec2 = Vec2::new(-100_000.0, -100_000.0);

    fn door_interaction_test_app() -> App {
        let definition = LevelDefinition::load_validated(
            "assets/fixtures/doors.tmx",
            &["invert_controls", "swap_abilities"],
            &["intro_default"],
        )
        .expect("door fixture should validate");
        let mut image_assets = Assets::<Image>::default();
        let closed_door_image = image_assets.add(Image::default());
        let button_unpressed_image = image_assets.add(Image::default());
        let button_pressed_image = image_assets.add(Image::default());
        let mut app = App::new();
        app.insert_resource(GameTuning::default())
            .insert_resource(image_assets)
            .insert_resource(definition.collision_geometry())
            .init_resource::<InteractionContacts>()
            .add_systems(Update, trigger_nearby_interactables);
        for object in &definition.objects {
            match object {
                LevelObject::Door { id, bounds, .. } => {
                    let center = (bounds.min + bounds.max) / 2.0;
                    app.world_mut().spawn((
                        RuntimeDoor {
                            id: *id,
                            bounds: *bounds,
                            is_open: false,
                            closed_image: closed_door_image.clone(),
                        },
                        Sprite::from_image(closed_door_image.clone()),
                        Transform::from_translation(center.extend(1.0)),
                        Visibility::Visible,
                    ));
                }
                LevelObject::Button {
                    id,
                    door_id,
                    bounds,
                } => {
                    let center = (bounds.min + bounds.max) / 2.0;
                    app.world_mut().spawn((
                        RuntimeButton {
                            id: *id,
                            door_id: *door_id,
                            bounds: *bounds,
                            is_pressed: false,
                            unpressed_image: button_unpressed_image.clone(),
                            pressed_image: button_pressed_image.clone(),
                        },
                        Sprite::from_image(button_unpressed_image.clone()),
                        Transform::from_translation(center.extend(1.0)),
                    ));
                }
                _ => {}
            }
        }
        for player in PlayerId::ALL {
            app.world_mut().spawn((
                PlayerIdentity::for_player(player),
                Transform::from_translation(PARKED_POSITION.extend(0.0)),
            ));
        }
        app
    }

    fn door_entity(app: &mut App, id: StableObjectId) -> Entity {
        let world = app.world_mut();
        world
            .query::<(Entity, &RuntimeDoor)>()
            .iter(world)
            .find_map(|(entity, door)| (door.id == id).then_some(entity))
            .expect("door should be spawned")
    }

    fn button_entities(app: &mut App, door_id: StableObjectId) -> Vec<Entity> {
        let world = app.world_mut();
        world
            .query::<(Entity, &RuntimeButton)>()
            .iter(world)
            .filter_map(|(entity, button)| (button.door_id == door_id).then_some(entity))
            .collect()
    }

    fn button_center(app: &mut App, id: StableObjectId) -> Vec2 {
        let world = app.world_mut();
        let entity = world
            .query::<(Entity, &RuntimeButton)>()
            .iter(world)
            .find_map(|(entity, button)| (button.id == id).then_some(entity))
            .expect("button should be spawned");
        let button = world.get::<RuntimeButton>(entity).unwrap();
        (button.bounds.min + button.bounds.max) / 2.0
    }

    fn set_player_position(app: &mut App, player: PlayerId, position: Vec2) {
        let world = app.world_mut();
        let entity = world
            .query::<(Entity, &PlayerIdentity)>()
            .iter(world)
            .find_map(|(entity, identity)| (identity.player_id() == player).then_some(entity))
            .expect("player should be spawned");
        world.get_mut::<Transform>(entity).unwrap().translation = position.extend(0.0);
    }

    #[test]
    fn either_player_toggles_a_door_once_and_syncs_all_linked_buttons() {
        let mut app = door_interaction_test_app();
        let red_door = StableObjectId::new(LevelId::new(88), 7);
        let red_buttons = button_entities(&mut app, red_door);
        assert_eq!(red_buttons.len(), 2);
        let first_button = StableObjectId::new(LevelId::new(88), 9);
        let position = button_center(&mut app, first_button);
        set_player_position(&mut app, PlayerId::One, position);
        set_player_position(&mut app, PlayerId::Two, position);
        app.update();

        let door = door_entity(&mut app, red_door);
        assert!(app.world().get::<RuntimeDoor>(door).unwrap().is_open);
        assert_eq!(
            *app.world().get::<Visibility>(door).unwrap(),
            Visibility::Hidden
        );
        assert!(
            !app.world()
                .resource::<CollisionGeometry>()
                .doors
                .iter()
                .any(|door| door.id == red_door)
        );
        assert!(red_buttons.iter().all(|entity| {
            let button = app.world().get::<RuntimeButton>(*entity).unwrap();
            let sprite = app.world().get::<Sprite>(*entity).unwrap();
            button.is_pressed && sprite.image.id() == button.pressed_image.id()
        }));

        let second_button = StableObjectId::new(LevelId::new(88), 10);
        let position = button_center(&mut app, second_button);
        set_player_position(&mut app, PlayerId::Two, position);
        app.update();

        assert!(!app.world().get::<RuntimeDoor>(door).unwrap().is_open);
        assert_eq!(
            *app.world().get::<Visibility>(door).unwrap(),
            Visibility::Visible
        );
        assert!(
            app.world()
                .resource::<CollisionGeometry>()
                .doors
                .iter()
                .any(|door| door.id == red_door)
        );
        assert!(red_buttons.iter().all(|entity| {
            let button = app.world().get::<RuntimeButton>(*entity).unwrap();
            let sprite = app.world().get::<Sprite>(*entity).unwrap();
            !button.is_pressed && sprite.image.id() == button.unpressed_image.id()
        }));
    }

    #[test]
    fn a_door_button_toggles_once_per_entry_not_every_tick() {
        let mut app = door_interaction_test_app();
        let red_door = StableObjectId::new(LevelId::new(88), 7);
        let button = StableObjectId::new(LevelId::new(88), 9);
        let position = button_center(&mut app, button);
        let door = door_entity(&mut app, red_door);

        set_player_position(&mut app, PlayerId::One, position);
        app.update();
        assert!(app.world().get::<RuntimeDoor>(door).unwrap().is_open);

        app.update();
        app.update();
        assert!(app.world().get::<RuntimeDoor>(door).unwrap().is_open);

        set_player_position(&mut app, PlayerId::One, PARKED_POSITION);
        app.update();
        assert!(app.world().get::<RuntimeDoor>(door).unwrap().is_open);

        set_player_position(&mut app, PlayerId::One, position);
        app.update();
        assert!(!app.world().get::<RuntimeDoor>(door).unwrap().is_open);
    }
}
