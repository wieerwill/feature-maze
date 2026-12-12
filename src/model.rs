use bevy::prelude::{Component, Resource};

pub const MAX_ABILITY_SLOTS: usize = 4;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum PlayerId {
    One,
    Two,
}

impl PlayerId {
    pub const ALL: [Self; 2] = [Self::One, Self::Two];

    pub const fn character(self) -> CharacterKind {
        match self {
            Self::One => CharacterKind::Witch,
            Self::Two => CharacterKind::Druid,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum CharacterKind {
    Witch,
    Druid,
}

impl CharacterKind {
    pub const fn can_traverse(self, terrain: TerrainKind) -> bool {
        match terrain {
            TerrainKind::Ground => true,
            TerrainKind::Chasm => matches!(self, Self::Witch),
            TerrainKind::Tunnel => matches!(self, Self::Druid),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum TerrainKind {
    Ground,
    Chasm,
    Tunnel,
}

#[derive(Component, Clone, Copy, Debug, Eq, PartialEq)]
#[component(immutable)]
pub struct PlayerIdentity {
    player_id: PlayerId,
    character: CharacterKind,
}

impl PlayerIdentity {
    pub const fn for_player(player_id: PlayerId) -> Self {
        Self {
            player_id,
            character: player_id.character(),
        }
    }

    pub const fn player_id(self) -> PlayerId {
        self.player_id
    }

    pub const fn character(self) -> CharacterKind {
        self.character
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum AbilityKind {
    RedFireball,
    BlueFireball,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum AbilitySlot {
    One,
    Two,
    Three,
    Four,
}

impl AbilitySlot {
    const fn index(self) -> usize {
        match self {
            Self::One => 0,
            Self::Two => 1,
            Self::Three => 2,
            Self::Four => 3,
        }
    }
}

#[derive(Component, Clone, Copy, Debug, Eq, PartialEq)]
pub struct AbilitySlots {
    slots: [Option<AbilityKind>; MAX_ABILITY_SLOTS],
}

impl AbilitySlots {
    pub const fn single(ability: AbilityKind) -> Self {
        let mut slots = [None; MAX_ABILITY_SLOTS];
        slots[0] = Some(ability);
        Self { slots }
    }

    pub const fn starting_for(character: CharacterKind) -> Self {
        let ability = match character {
            CharacterKind::Witch => AbilityKind::RedFireball,
            CharacterKind::Druid => AbilityKind::BlueFireball,
        };
        Self::single(ability)
    }

    pub const fn get(self, slot: AbilitySlot) -> Option<AbilityKind> {
        self.slots[slot.index()]
    }

    pub fn set(&mut self, slot: AbilitySlot, ability: Option<AbilityKind>) -> Option<AbilityKind> {
        std::mem::replace(&mut self.slots[slot.index()], ability)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AbilityPreset {
    witch: AbilitySlots,
    druid: AbilitySlots,
}

impl AbilityPreset {
    pub const fn new(witch: AbilitySlots, druid: AbilitySlots) -> Self {
        Self { witch, druid }
    }

    pub const fn slots_for(self, character: CharacterKind) -> AbilitySlots {
        match character {
            CharacterKind::Witch => self.witch,
            CharacterKind::Druid => self.druid,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct LevelId(u32);

impl LevelId {
    pub const fn new(id: u32) -> Self {
        Self(id)
    }

    pub const fn get(self) -> u32 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct StableObjectId {
    level: LevelId,
    object: u32,
}

impl StableObjectId {
    pub const fn new(level: LevelId, object: u32) -> Self {
        Self { level, object }
    }

    pub const fn level(self) -> LevelId {
        self.level
    }

    pub const fn object(self) -> u32 {
        self.object
    }
}

#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct GameTuning {
    pub tile_size_world_units: f32,
    pub viewport_tiles_x: u32,
    pub viewport_tiles_y: u32,
    pub camera_margin_tiles: f32,
    pub movement_speed_tiles_per_second: f32,
    pub projectile_speed_tiles_per_second: f32,
    pub projectile_range_tiles: f32,
    pub projectile_lifetime_gameplay_seconds: f32,
    pub interaction_range_tiles: f32,
    pub slow_motion_scale: f32,
    pub slow_motion_real_seconds: f32,
    pub input_deadzone: f32,
    pub mana_max_percent: f32,
    pub mana_cost_percent: f32,
    pub mana_regeneration_percent_per_second: f32,
    pub cast_cooldown_seconds: f32,
}

impl Default for GameTuning {
    fn default() -> Self {
        Self {
            tile_size_world_units: 32.0,
            viewport_tiles_x: 32,
            viewport_tiles_y: 18,
            camera_margin_tiles: 1.0,
            movement_speed_tiles_per_second: 4.0,
            projectile_speed_tiles_per_second: 8.0,
            projectile_range_tiles: 12.0,
            projectile_lifetime_gameplay_seconds: 1.5,
            interaction_range_tiles: 1.0,
            slow_motion_scale: 0.35,
            slow_motion_real_seconds: 0.6,
            input_deadzone: 0.2,
            mana_max_percent: 100.0,
            mana_cost_percent: 10.0,
            mana_regeneration_percent_per_second: 3.0,
            cast_cooldown_seconds: 0.5,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn player_ids_have_fixed_distinct_identities() {
        let witch = PlayerIdentity::for_player(PlayerId::One);
        let druid = PlayerIdentity::for_player(PlayerId::Two);

        assert_eq!(PlayerId::ALL, [PlayerId::One, PlayerId::Two]);
        assert_eq!(witch.character(), CharacterKind::Witch);
        assert_eq!(druid.character(), CharacterKind::Druid);
        assert_ne!(witch, druid);
    }

    #[test]
    fn ability_changes_do_not_change_identity_or_traversal() {
        let identity = PlayerIdentity::for_player(PlayerId::One);
        let mut abilities = AbilitySlots::starting_for(identity.character());

        assert!(identity.character().can_traverse(TerrainKind::Chasm));
        assert!(!identity.character().can_traverse(TerrainKind::Tunnel));

        let druid = PlayerIdentity::for_player(PlayerId::Two);
        let mut druid_abilities = AbilitySlots::starting_for(druid.character());
        assert!(!druid.character().can_traverse(TerrainKind::Chasm));
        assert!(druid.character().can_traverse(TerrainKind::Tunnel));
        druid_abilities.set(AbilitySlot::One, Some(AbilityKind::RedFireball));
        assert_eq!(druid.player_id(), PlayerId::Two);
        assert_eq!(druid.character(), CharacterKind::Druid);
        assert!(!druid.character().can_traverse(TerrainKind::Chasm));
        assert!(druid.character().can_traverse(TerrainKind::Tunnel));
        assert_eq!(
            abilities.set(AbilitySlot::One, Some(AbilityKind::BlueFireball)),
            Some(AbilityKind::RedFireball)
        );
        assert_eq!(identity.player_id(), PlayerId::One);
        assert_eq!(identity.character(), CharacterKind::Witch);
        assert!(identity.character().can_traverse(TerrainKind::Chasm));
        assert!(!identity.character().can_traverse(TerrainKind::Tunnel));
    }

    #[test]
    fn stable_object_ids_are_scoped_by_level() {
        let first = StableObjectId::new(LevelId::new(1), 42);
        let second = StableObjectId::new(LevelId::new(2), 42);

        assert_ne!(first, second);
        assert_eq!(first.level().get(), 1);
        assert_eq!(first.object(), 42);
    }

    #[test]
    fn ability_and_tuning_defaults_are_centralized() {
        let tuning = GameTuning::default();
        let witch = AbilitySlots::starting_for(CharacterKind::Witch);
        let druid = AbilitySlots::starting_for(CharacterKind::Druid);

        assert_eq!(witch.get(AbilitySlot::One), Some(AbilityKind::RedFireball));
        assert_eq!(druid.get(AbilitySlot::One), Some(AbilityKind::BlueFireball));
        assert_eq!(witch.get(AbilitySlot::Four), None);
        assert_eq!(druid.get(AbilitySlot::Four), None);
        assert_eq!(tuning.tile_size_world_units, 32.0);
        assert_eq!(tuning.movement_speed_tiles_per_second, 4.0);
        assert_eq!(tuning.projectile_speed_tiles_per_second, 8.0);
        assert_eq!(tuning.projectile_range_tiles, 12.0);
        assert_eq!(tuning.projectile_lifetime_gameplay_seconds, 1.5);
        assert_eq!(tuning.slow_motion_scale, 0.35);
        assert_eq!(tuning.slow_motion_real_seconds, 0.6);
        assert_eq!(tuning.mana_max_percent, 100.0);
        assert_eq!(tuning.mana_cost_percent, 10.0);
        assert_eq!(tuning.mana_regeneration_percent_per_second, 3.0);
        assert_eq!(tuning.cast_cooldown_seconds, 0.5);
    }
}
