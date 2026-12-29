use std::{
    collections::{HashMap, HashSet},
    path::{Component as PathComponent, Path},
};

use bevy::prelude::{Component, Resource, UVec2, Vec2};
use bevy_ecs_tiled::{
    prelude::{TilemapAnchor, TilemapGridSize, TilemapSize, TilemapTileSize, TilemapType},
    tiled::{self, ObjectShape, Orientation, PropertyValue},
};

use crate::model::{AbilityKind, CharacterKind, LevelId, StableObjectId};
use crate::world::terrain::TerrainId;

const ASSET_ROOT: &str = "assets";
const MAP_WIDTH_TILES: u32 = 32;
const TILE_SIZE_PIXELS: u32 = 32;
const TILE_SIZE_WORLD_UNITS: f32 = 32.0;
const MIN_GOAL_WIDTH: f32 = 64.0;
const MIN_GOAL_HEIGHT: f32 = 32.0;

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct FeatureId(String);

impl FeatureId {
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct PresetId(String);

impl PresetId {
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldRect {
    pub min: Vec2,
    pub max: Vec2,
}

impl WorldRect {
    pub fn from_center(center: Vec2, half_extents: Vec2) -> Self {
        Self {
            min: center - half_extents,
            max: center + half_extents,
        }
    }

    pub fn center(self) -> Vec2 {
        (self.min + self.max) / 2.0
    }

    pub fn size(self) -> Vec2 {
        self.max - self.min
    }

    pub fn expanded(self, amount: Vec2) -> Self {
        Self {
            min: self.min - amount,
            max: self.max + amount,
        }
    }

    /// Points on the boundary count as inside for trigger entry.
    pub fn contains(self, point: Vec2) -> bool {
        point.x >= self.min.x
            && point.x <= self.max.x
            && point.y >= self.min.y
            && point.y <= self.max.y
    }

    /// A spawn may touch a wall as long as the rectangles share no area.
    pub fn overlaps(self, other: Self) -> bool {
        self.min.x < other.max.x
            && self.max.x > other.min.x
            && self.min.y < other.max.y
            && self.max.y > other.min.y
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TraversalRect {
    pub allowed_character: CharacterKind,
    pub bounds: WorldRect,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BarrierGeometry {
    pub id: StableObjectId,
    pub color: AbilityKind,
    pub bounds: WorldRect,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DoorGeometry {
    pub id: StableObjectId,
    pub bounds: WorldRect,
}

#[derive(Component, Clone, Copy, Debug, Eq, PartialEq)]
pub struct BarrierState {
    pub id: StableObjectId,
    pub color: AbilityKind,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GroundTerrain {
    pub tile_position: UVec2,
    pub id: TerrainId,
}

#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct CollisionGeometry {
    pub bounds: Option<WorldRect>,
    pub solids: Vec<WorldRect>,
    pub barriers: Vec<BarrierGeometry>,
    pub doors: Vec<DoorGeometry>,
    pub traversals: Vec<TraversalRect>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum LevelObject {
    Spawn {
        id: StableObjectId,
        character: CharacterKind,
        position: Vec2,
    },
    Solid {
        id: StableObjectId,
        bounds: WorldRect,
    },
    Traversal {
        id: StableObjectId,
        character: CharacterKind,
        bounds: WorldRect,
    },
    Barrier {
        id: StableObjectId,
        color: AbilityKind,
        bounds: WorldRect,
    },
    /// A destroyable stone: a distinct authored class with barrier semantics,
    /// so blocking, matching-projectile destruction, and reset restore are shared.
    Destructible {
        id: StableObjectId,
        color: AbilityKind,
        bounds: WorldRect,
    },
    Door {
        id: StableObjectId,
        color: AbilityKind,
        bounds: WorldRect,
    },
    Button {
        id: StableObjectId,
        door_id: StableObjectId,
        bounds: WorldRect,
    },
    OverlapTrigger {
        id: StableObjectId,
        feature_id: FeatureId,
        bounds: WorldRect,
    },
    Goal {
        id: StableObjectId,
        bounds: WorldRect,
        destination: Option<String>,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct LevelDefinition {
    pub source: String,
    pub id: LevelId,
    pub size_tiles: UVec2,
    pub tile_size_pixels: UVec2,
    pub initial_preset: PresetId,
    /// Whole seconds allowed per attempt; `None` means the level is untimed.
    pub time_limit_seconds: Option<u32>,
    /// Looping background track, relative to `assets/`; `None` means silence.
    pub music_path: Option<String>,
    pub ground_terrain: Vec<GroundTerrain>,
    pub objects: Vec<LevelObject>,
}

impl LevelDefinition {
    pub fn collision_geometry(&self) -> CollisionGeometry {
        let world_size = Vec2::new(
            self.size_tiles.x as f32 * self.tile_size_pixels.x as f32,
            self.size_tiles.y as f32 * self.tile_size_pixels.y as f32,
        );
        CollisionGeometry {
            bounds: Some(WorldRect {
                min: -world_size / 2.0,
                max: world_size / 2.0,
            }),
            solids: self
                .objects
                .iter()
                .filter_map(|object| match object {
                    LevelObject::Solid { bounds, .. } => Some(*bounds),
                    _ => None,
                })
                .collect(),
            barriers: self
                .objects
                .iter()
                .filter_map(|object| match object {
                    // Stones share barrier collision geometry: they block players
                    // and are removed by matching projectile hits.
                    LevelObject::Barrier { id, color, bounds }
                    | LevelObject::Destructible { id, color, bounds } => Some(BarrierGeometry {
                        id: *id,
                        color: *color,
                        bounds: *bounds,
                    }),
                    _ => None,
                })
                .collect(),
            doors: self
                .objects
                .iter()
                .filter_map(|object| match object {
                    LevelObject::Door { id, bounds, .. } => Some(DoorGeometry {
                        id: *id,
                        bounds: *bounds,
                    }),
                    _ => None,
                })
                .collect(),
            traversals: self
                .objects
                .iter()
                .filter_map(|object| match object {
                    LevelObject::Traversal {
                        character, bounds, ..
                    } => Some(TraversalRect {
                        allowed_character: *character,
                        bounds: *bounds,
                    }),
                    _ => None,
                })
                .collect(),
        }
    }

    pub fn load(path: impl AsRef<Path>) -> Result<Self, String> {
        let path = path.as_ref();
        if path.is_absolute() {
            return Err(format!("level path must be relative: {}", path.display()));
        }

        let mut loader = tiled::Loader::new();
        let map = loader
            .load_tmx_map(path)
            .map_err(|error| format!("{}: {error}", path.display()))?;
        Self::from_tiled_map(&map)
    }

    pub fn load_validated(
        path: impl AsRef<Path>,
        feature_ids: &[&str],
        preset_ids: &[&str],
    ) -> Result<Self, String> {
        let level = Self::load(path)?;
        level.validate(feature_ids, preset_ids)?;
        Ok(level)
    }

    pub fn validate<'a>(
        &'a self,
        feature_ids: &'a [&'a str],
        preset_ids: &'a [&'a str],
    ) -> Result<(), String> {
        self.validate_dimensions()?;
        let world_half_size = Vec2::new(
            self.size_tiles.x as f32 * TILE_SIZE_WORLD_UNITS / 2.0,
            self.size_tiles.y as f32 * TILE_SIZE_WORLD_UNITS / 2.0,
        );
        let mut validation = LevelValidation {
            source: &self.source,
            id: self.id,
            map_min: -world_half_size,
            map_max: world_half_size,
            features: feature_ids.iter().copied().collect(),
            // A button can reference a door that appears later in the map.
            door_ids: self.door_ids(),
            object_ids: HashSet::new(),
            spawns: HashSet::new(),
            goal_count: 0,
        };
        for object in &self.objects {
            validation.validate_object(object, &self.objects)?;
        }
        validation.finish()?;
        self.validate_music_reference()?;
        self.validate_initial_preset(preset_ids)
    }

    fn validate_dimensions(&self) -> Result<(), String> {
        if self.size_tiles.x != MAP_WIDTH_TILES || self.size_tiles.y == 0 {
            return Err(format!(
                "{}: map must be finite, 32 tiles wide, and have positive height",
                self.source
            ));
        }
        if self.tile_size_pixels != UVec2::splat(TILE_SIZE_PIXELS) {
            return Err(format!(
                "{}: tile size must be 32 by 32 pixels",
                self.source
            ));
        }
        Ok(())
    }

    fn door_ids(&self) -> HashSet<u32> {
        self.objects
            .iter()
            .filter_map(|object| match object {
                LevelObject::Door { id, .. } => Some(id.object()),
                _ => None,
            })
            .collect()
    }

    fn validate_music_reference(&self) -> Result<(), String> {
        let Some(music_path) = &self.music_path else {
            return Ok(());
        };
        validate_music_path(music_path, &self.source)?;
        if !Path::new(ASSET_ROOT).join(music_path).is_file() {
            return Err(format!(
                "{}: music '{music_path}' does not exist below {ASSET_ROOT}/",
                self.source
            ));
        }
        Ok(())
    }

    fn validate_initial_preset(&self, preset_ids: &[&str]) -> Result<(), String> {
        if preset_ids.contains(&self.initial_preset.as_str()) {
            return Ok(());
        }
        Err(format!(
            "{}: unknown initial_preset_id '{}'",
            self.source,
            self.initial_preset.as_str()
        ))
    }

    pub fn from_tiled_map(map: &tiled::Map) -> Result<Self, String> {
        validate_map_header(map)?;
        let source = map.source.display().to_string();
        let id = level_id_property(map)?;
        let initial_preset =
            string_property(&map.properties, "initial_preset_id", &source).map(PresetId)?;
        let time_limit_seconds = time_limit_property(map)?;
        let music_path = music_property(&map.properties, &source)?;
        let (ground_terrain, objects) = parse_level_layers(map, id)?;

        Ok(Self {
            source,
            id,
            size_tiles: UVec2::new(map.width, map.height),
            tile_size_pixels: UVec2::new(map.tile_width, map.tile_height),
            initial_preset,
            time_limit_seconds,
            music_path,
            ground_terrain,
            objects,
        })
    }
}

const ALLOWED_MAP_PROPERTIES: [&str; 4] = [
    "level_id",
    "initial_preset_id",
    "time_limit_seconds",
    "music",
];
const REQUIRED_LAYERS: [&str; 5] = ["Ground", "Decoration", "Collision", "Traversal", "Gameplay"];

fn validate_map_header(map: &tiled::Map) -> Result<(), String> {
    let source = map.source.display();
    if map.orientation != Orientation::Orthogonal {
        return Err(format!("{source}: expected an orthogonal map"));
    }
    if map.infinite() {
        return Err(format!("{source}: infinite maps are not supported"));
    }
    if map.width != MAP_WIDTH_TILES || map.height == 0 {
        return Err(format!(
            "{source}: map must be finite, 32 tiles wide, and have positive height"
        ));
    }
    if map.tile_width != TILE_SIZE_PIXELS || map.tile_height != TILE_SIZE_PIXELS {
        return Err(format!("{source}: tile size must be 32 by 32 pixels"));
    }
    if let Some(name) = map
        .properties
        .keys()
        .find(|name| !ALLOWED_MAP_PROPERTIES.contains(&name.as_str()))
    {
        return Err(format!("{source}: unknown map property '{name}'"));
    }
    Ok(())
}

fn level_id_property(map: &tiled::Map) -> Result<LevelId, String> {
    match map.properties.get("level_id") {
        Some(PropertyValue::IntValue(id)) if *id > 0 => Ok(LevelId::new(*id as u32)),
        _ => Err(format!(
            "{}: level_id must be a positive integer",
            map.source.display()
        )),
    }
}

fn time_limit_property(map: &tiled::Map) -> Result<Option<u32>, String> {
    match map.properties.get("time_limit_seconds") {
        None => Ok(None),
        Some(PropertyValue::IntValue(seconds)) if *seconds > 0 => Ok(Some(*seconds as u32)),
        Some(_) => Err(format!(
            "{}: time_limit_seconds must be a positive integer",
            map.source.display()
        )),
    }
}

fn parse_level_layers(
    map: &tiled::Map,
    level_id: LevelId,
) -> Result<(Vec<GroundTerrain>, Vec<LevelObject>), String> {
    let mut ground_terrain = Vec::new();
    let mut objects = Vec::new();
    let mut layer_names = HashSet::new();
    for layer in map.layers() {
        validate_layer_header(map, layer)?;
        if !layer_names.insert(layer.name.clone()) {
            return Err(format!(
                "{}: duplicate layer '{}'",
                map.source.display(),
                layer.name
            ));
        }
        if let Some(tile_layer) = layer.as_tile_layer() {
            if layer.name == "Ground" {
                collect_ground_terrain(map, tile_layer, &mut ground_terrain)?;
            }
            continue;
        }
        let object_layer = layer.as_object_layer().expect("validated object layer");
        let layer_offset = Vec2::new(layer.offset_x, layer.offset_y);
        for object in object_layer.objects() {
            objects.push(parse_level_object(
                map,
                &layer.name,
                layer_offset,
                &object,
                level_id,
            )?);
        }
    }
    for required in REQUIRED_LAYERS {
        if !layer_names.contains(required) {
            return Err(format!(
                "{}: missing required layer '{required}'",
                map.source.display()
            ));
        }
    }
    Ok((ground_terrain, objects))
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum LayerKind {
    Tile,
    Object,
}

impl LayerKind {
    fn from_name(name: &str) -> Option<Self> {
        match name {
            "Ground" | "Decoration" => Some(Self::Tile),
            "Collision" | "Traversal" | "Gameplay" => Some(Self::Object),
            _ => None,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Tile => "tile",
            Self::Object => "object",
        }
    }

    fn matches(self, layer: &tiled::Layer) -> bool {
        match self {
            Self::Tile => layer.as_tile_layer().is_some(),
            Self::Object => layer.as_object_layer().is_some(),
        }
    }
}

fn validate_layer_header(map: &tiled::Map, layer: tiled::Layer) -> Result<(), String> {
    let source = map.source.display();
    if layer.offset_x != 0.0 || layer.offset_y != 0.0 {
        return Err(format!(
            "{source} layer '{}': layer offsets are not supported",
            layer.name
        ));
    }
    let Some(kind) = LayerKind::from_name(&layer.name) else {
        return Err(format!("{source}: unknown layer '{}'", layer.name));
    };
    if !kind.matches(&layer) {
        return Err(format!(
            "{source} layer '{}': expected {} layer",
            layer.name,
            kind.label()
        ));
    }
    Ok(())
}

fn collect_ground_terrain(
    map: &tiled::Map,
    tile_layer: tiled::TileLayer,
    ground_terrain: &mut Vec<GroundTerrain>,
) -> Result<(), String> {
    for y in 0..map.height as i32 {
        for x in 0..map.width as i32 {
            let Some(tile) = tile_layer
                .get_tile(x, y)
                .and_then(|layer_tile| layer_tile.get_tile())
            else {
                continue;
            };
            let Some(value) = tile.properties.get("terrain_id") else {
                continue;
            };
            let PropertyValue::StringValue(terrain_id) = value else {
                return Err(format!(
                    "{} Ground tile ({x}, {y}): terrain_id must be a string",
                    map.source.display()
                ));
            };
            let id = TerrainId::parse(terrain_id).map_err(|error| {
                format!("{} Ground tile ({x}, {y}): {error}", map.source.display())
            })?;
            ground_terrain.push(GroundTerrain {
                tile_position: UVec2::new(x as u32, y as u32),
                id,
            });
        }
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum LevelObjectClass {
    Solid,
    WitchOnly,
    DruidOnly,
    Spawn,
    Barrier,
    Destructible,
    Door,
    Button,
    OverlapTrigger,
    Goal,
}

impl LevelObjectClass {
    fn from_layer_and_class(layer: &str, class: &str) -> Option<Self> {
        match (layer, class) {
            ("Collision", "Solid") => Some(Self::Solid),
            ("Traversal", "WitchOnly") => Some(Self::WitchOnly),
            ("Traversal", "DruidOnly") => Some(Self::DruidOnly),
            ("Gameplay", "Spawn") => Some(Self::Spawn),
            ("Gameplay", "Barrier") => Some(Self::Barrier),
            ("Gameplay", "Destructible") => Some(Self::Destructible),
            ("Gameplay", "Door") => Some(Self::Door),
            ("Gameplay", "Button") => Some(Self::Button),
            ("Gameplay", "OverlapTrigger") => Some(Self::OverlapTrigger),
            ("Gameplay", "Goal") => Some(Self::Goal),
            _ => None,
        }
    }

    fn allowed_properties(self) -> &'static [&'static str] {
        match self {
            Self::Solid | Self::WitchOnly | Self::DruidOnly => &[],
            Self::Spawn => &["character"],
            Self::Barrier | Self::Destructible | Self::Door => &["color"],
            Self::Button => &["door_id"],
            Self::OverlapTrigger => &["feature_id"],
            Self::Goal => &["destination"],
        }
    }
}

fn ensure_only_allowed_properties(
    properties: &tiled::Properties,
    allowed_properties: &[&str],
    context: &str,
) -> Result<(), String> {
    let Some(name) = properties
        .keys()
        .find(|name| !allowed_properties.contains(&name.as_str()))
    else {
        return Ok(());
    };
    Err(format!("{context}: unknown property '{name}'"))
}

fn parse_level_object(
    map: &tiled::Map,
    layer: &str,
    layer_offset: Vec2,
    object: &tiled::Object,
    level_id: LevelId,
) -> Result<LevelObject, String> {
    let id = StableObjectId::new(level_id, object.id());
    let context = format!("{} object {}", map.source.display(), object.id());
    let class_name = object.user_type.as_str();
    let Some(class) = LevelObjectClass::from_layer_and_class(layer, class_name) else {
        return Err(format!(
            "{context}: unsupported class {class_name} on {layer}"
        ));
    };
    ensure_only_allowed_properties(&object.properties, class.allowed_properties(), &context)?;
    if object.rotation != 0.0 {
        return Err(format!("{context}: rotated objects are not supported"));
    }

    let tiled_position = Vec2::new(object.x, object.y) + layer_offset;
    let bounds = || rectangle_bounds(map, tiled_position, &object.shape, &context);
    match class {
        LevelObjectClass::Solid => Ok(LevelObject::Solid {
            id,
            bounds: bounds()?,
        }),
        LevelObjectClass::WitchOnly => Ok(LevelObject::Traversal {
            id,
            character: CharacterKind::Witch,
            bounds: bounds()?,
        }),
        LevelObjectClass::DruidOnly => Ok(LevelObject::Traversal {
            id,
            character: CharacterKind::Druid,
            bounds: bounds()?,
        }),
        LevelObjectClass::Spawn => Ok(LevelObject::Spawn {
            id,
            character: character_property(&object.properties, &context)?,
            position: point_position(map, tiled_position, &object.shape, &context)?,
        }),
        LevelObjectClass::Barrier => Ok(LevelObject::Barrier {
            id,
            color: ability_property(&object.properties, &context)?,
            bounds: bounds()?,
        }),
        LevelObjectClass::Destructible => Ok(LevelObject::Destructible {
            id,
            color: ability_property(&object.properties, &context)?,
            bounds: bounds()?,
        }),
        LevelObjectClass::Door => Ok(LevelObject::Door {
            id,
            color: ability_property(&object.properties, &context)?,
            bounds: bounds()?,
        }),
        LevelObjectClass::Button => Ok(LevelObject::Button {
            id,
            door_id: StableObjectId::new(
                id.level(),
                integer_property(&object.properties, "door_id", &context)?,
            ),
            bounds: bounds()?,
        }),
        LevelObjectClass::OverlapTrigger => Ok(LevelObject::OverlapTrigger {
            id,
            feature_id: feature_property(&object.properties, &context)?,
            bounds: bounds()?,
        }),
        LevelObjectClass::Goal => Ok(LevelObject::Goal {
            id,
            bounds: bounds()?,
            destination: goal_destination_property(&object.properties, &context)?,
        }),
    }
}

struct LevelValidation<'a> {
    source: &'a str,
    id: LevelId,
    map_min: Vec2,
    map_max: Vec2,
    features: HashSet<&'a str>,
    door_ids: HashSet<u32>,
    object_ids: HashSet<u32>,
    spawns: HashSet<CharacterKind>,
    goal_count: usize,
}

impl LevelValidation<'_> {
    fn validate_object(
        &mut self,
        object: &LevelObject,
        all_objects: &[LevelObject],
    ) -> Result<(), String> {
        let object_id = object.id().object();
        let context = format!("{} object {object_id}", self.source);
        if object_id == 0 || !self.object_ids.insert(object_id) {
            return Err(format!("{context}: object ID must be nonzero and unique"));
        }

        match object {
            LevelObject::Spawn {
                character,
                position,
                ..
            } => self.validate_spawn(*character, *position, &context, all_objects),
            LevelObject::Solid { bounds, .. }
            | LevelObject::Traversal { bounds, .. }
            | LevelObject::Barrier { bounds, .. }
            | LevelObject::Destructible { bounds, .. }
            | LevelObject::Door { bounds, .. }
            | LevelObject::Button { bounds, .. }
            | LevelObject::OverlapTrigger { bounds, .. }
            | LevelObject::Goal { bounds, .. } => {
                self.validate_bounds(*bounds, &context)?;
                self.validate_object_rules(object, *bounds, &context)
            }
        }
    }

    fn validate_spawn(
        &mut self,
        character: CharacterKind,
        position: Vec2,
        context: &str,
        all_objects: &[LevelObject],
    ) -> Result<(), String> {
        if !self.spawns.insert(character) {
            return Err(format!(
                "{context}: duplicate {} spawn",
                character_name(character)
            ));
        }
        if !tile_center(position, self.map_min) {
            return Err(format!("{context}: spawn must be at a tile center"));
        }
        if !safe_player_position(position, self.map_min, self.map_max, all_objects) {
            return Err(format!(
                "{context}: spawn body is outside bounds or overlaps a solid object"
            ));
        }
        Ok(())
    }

    fn validate_bounds(&self, bounds: WorldRect, context: &str) -> Result<(), String> {
        if bounds.min.x < self.map_min.x
            || bounds.min.y < self.map_min.y
            || bounds.max.x > self.map_max.x
            || bounds.max.y > self.map_max.y
        {
            return Err(format!("{context}: rectangle is outside map bounds"));
        }
        let size = bounds.size();
        if size.x <= 0.0 || size.y <= 0.0 {
            return Err(format!("{context}: rectangle must have nonzero area"));
        }
        if !grid_aligned(bounds.min.x - self.map_min.x)
            || !grid_aligned(bounds.min.y - self.map_min.y)
            || !grid_aligned(size.x)
            || !grid_aligned(size.y)
        {
            return Err(format!(
                "{context}: rectangle must align to the 32-pixel tile grid"
            ));
        }
        Ok(())
    }

    fn validate_object_rules(
        &mut self,
        object: &LevelObject,
        bounds: WorldRect,
        context: &str,
    ) -> Result<(), String> {
        match object {
            LevelObject::OverlapTrigger { feature_id, .. } => {
                self.validate_feature_reference(feature_id, context)
            }
            LevelObject::Goal { destination, .. } => {
                self.validate_goal_size(bounds.size(), context)?;
                self.goal_count += 1;
                if let Some(destination) = destination {
                    validate_goal_destination(destination, context)?;
                }
                Ok(())
            }
            LevelObject::Door { .. } | LevelObject::Button { .. } => {
                self.validate_door_or_button(object, bounds.size(), context)
            }
            _ => Ok(()),
        }
    }

    fn validate_feature_reference(
        &self,
        feature_id: &FeatureId,
        context: &str,
    ) -> Result<(), String> {
        if self.features.contains(feature_id.as_str()) {
            return Ok(());
        }
        Err(format!(
            "{context}: unknown feature_id '{}'",
            feature_id.as_str()
        ))
    }

    fn validate_goal_size(&self, size: Vec2, context: &str) -> Result<(), String> {
        if size.x >= MIN_GOAL_WIDTH && size.y >= MIN_GOAL_HEIGHT {
            return Ok(());
        }
        Err(format!(
            "{context}: goal must fit both player bodies (at least 64 by 32 world units)"
        ))
    }

    fn validate_door_or_button(
        &self,
        object: &LevelObject,
        size: Vec2,
        context: &str,
    ) -> Result<(), String> {
        if size != Vec2::splat(TILE_SIZE_WORLD_UNITS) {
            return Err(format!(
                "{context}: door and button rectangles must be 32 by 32 pixels"
            ));
        }
        let LevelObject::Button { door_id, .. } = object else {
            return Ok(());
        };
        if door_id.level() == self.id && self.door_ids.contains(&door_id.object()) {
            return Ok(());
        }
        Err(format!(
            "{context}: door_id {} does not reference a Door in this map",
            door_id.object()
        ))
    }

    fn finish(&self) -> Result<(), String> {
        if self.spawns != HashSet::from([CharacterKind::Witch, CharacterKind::Druid]) {
            return Err(format!(
                "{}: Gameplay must contain exactly one Witch and one Druid spawn",
                self.source
            ));
        }
        if self.goal_count == 0 {
            return Err(format!(
                "{}: map must contain at least one goal",
                self.source
            ));
        }
        Ok(())
    }
}

impl LevelObject {
    pub(crate) fn id(&self) -> StableObjectId {
        match self {
            Self::Spawn { id, .. }
            | Self::Solid { id, .. }
            | Self::Traversal { id, .. }
            | Self::Barrier { id, .. }
            | Self::Destructible { id, .. }
            | Self::Door { id, .. }
            | Self::Button { id, .. }
            | Self::OverlapTrigger { id, .. }
            | Self::Goal { id, .. } => *id,
        }
    }

    fn blocks_spawn(&self, body: WorldRect) -> bool {
        let bounds = match self {
            Self::Solid { bounds, .. }
            | Self::Barrier { bounds, .. }
            | Self::Destructible { bounds, .. }
            | Self::Door { bounds, .. } => bounds,
            _ => return false,
        };
        body.overlaps(*bounds)
    }
}

fn character_name(character: CharacterKind) -> &'static str {
    match character {
        CharacterKind::Witch => "Witch",
        CharacterKind::Druid => "Druid",
    }
}

fn grid_aligned(value: f32) -> bool {
    let grid_position = value / TILE_SIZE_WORLD_UNITS;
    (grid_position - grid_position.round()).abs() < 0.001
}

fn tile_center(position: Vec2, map_min: Vec2) -> bool {
    let local_grid_position = (position - map_min) / TILE_SIZE_WORLD_UNITS;
    is_half_integer(local_grid_position.x) && is_half_integer(local_grid_position.y)
}

fn is_half_integer(value: f32) -> bool {
    let offset = (value - 0.5).fract().abs();
    offset < 0.001 || offset > 0.999
}

fn safe_player_position(
    position: Vec2,
    map_min: Vec2,
    map_max: Vec2,
    objects: &[LevelObject],
) -> bool {
    let body = WorldRect::from_center(position, Vec2::splat(TILE_SIZE_WORLD_UNITS / 2.0));
    let inside_map = body.min.x >= map_min.x
        && body.min.y >= map_min.y
        && body.max.x <= map_max.x
        && body.max.y <= map_max.y;
    inside_map && !objects.iter().any(|object| object.blocks_spawn(body))
}

#[derive(Debug, Resource, Default)]
pub struct LevelRegistry {
    levels: HashMap<LevelId, LevelDefinition>,
}

impl LevelRegistry {
    pub fn load(paths: impl IntoIterator<Item = impl AsRef<Path>>) -> Result<Self, String> {
        let mut levels = HashMap::new();
        for path in paths {
            let definition = LevelDefinition::load(path)?;
            let id = definition.id;
            if levels.insert(id, definition).is_some() {
                return Err(format!("duplicate level_id {} in level registry", id.get()));
            }
        }
        Ok(Self { levels })
    }

    pub fn get(&self, id: LevelId) -> Option<&LevelDefinition> {
        self.levels.get(&id)
    }
}

pub fn centered_world_position(map: &tiled::Map, tiled_position: Vec2) -> Vec2 {
    let map_height = map.height as f32 * map.tile_height as f32;
    let tile_size = TilemapTileSize::new(map.tile_width as f32, map.tile_height as f32);
    let grid_size = TilemapGridSize::new(map.tile_width as f32, map.tile_height as f32);
    let map_size = TilemapSize::new(map.width, map.height);
    let map_type = TilemapType::Square;
    let mut offset = TilemapAnchor::Center.as_offset(&map_size, &grid_size, &tile_size, &map_type);
    offset.x -= tile_size.x / 2.0;
    offset.y -= tile_size.y / 2.0;
    offset + Vec2::new(tiled_position.x, map_height - tiled_position.y)
}

fn rectangle_bounds(
    map: &tiled::Map,
    tiled_position: Vec2,
    shape: &ObjectShape,
    context: &str,
) -> Result<WorldRect, String> {
    let ObjectShape::Rect { width, height } = shape else {
        return Err(format!("{context}: expected a rectangle"));
    };
    let top_left = centered_world_position(map, tiled_position);
    Ok(WorldRect {
        min: top_left + Vec2::new(0.0, -*height),
        max: top_left + Vec2::new(*width, 0.0),
    })
}

fn point_position(
    map: &tiled::Map,
    tiled_position: Vec2,
    shape: &ObjectShape,
    context: &str,
) -> Result<Vec2, String> {
    if !matches!(shape, ObjectShape::Point(..)) {
        return Err(format!("{context}: expected a point marker"));
    }
    Ok(centered_world_position(map, tiled_position))
}

fn string_property(
    properties: &tiled::Properties,
    name: &str,
    context: &str,
) -> Result<String, String> {
    match properties.get(name) {
        Some(PropertyValue::StringValue(value)) if !value.trim().is_empty() => Ok(value.clone()),
        _ => Err(format!("{context}: {name} must be a nonempty string")),
    }
}

fn integer_property(
    properties: &tiled::Properties,
    name: &str,
    context: &str,
) -> Result<u32, String> {
    match properties.get(name) {
        Some(PropertyValue::IntValue(value)) if *value > 0 => Ok(*value as u32),
        _ => Err(format!("{context}: {name} must be a positive integer")),
    }
}

fn feature_property(properties: &tiled::Properties, context: &str) -> Result<FeatureId, String> {
    string_property(properties, "feature_id", context).map(FeatureId)
}

fn goal_destination_property(
    properties: &tiled::Properties,
    context: &str,
) -> Result<Option<String>, String> {
    let Some(value) = properties.get("destination") else {
        return Ok(None);
    };
    let PropertyValue::StringValue(destination) = value else {
        return Err(format!("{context}: destination must be a string"));
    };
    validate_goal_destination(destination, context)?;
    Ok(Some(destination.clone()))
}

fn validate_goal_destination(destination: &str, context: &str) -> Result<(), String> {
    if !is_relative_path_with_extension(destination, "tmx") {
        return Err(format!(
            "{context}: destination must be a relative .tmx path without '..'"
        ));
    }
    Ok(())
}

fn music_property(properties: &tiled::Properties, context: &str) -> Result<Option<String>, String> {
    let Some(value) = properties.get("music") else {
        return Ok(None);
    };
    let PropertyValue::StringValue(music) = value else {
        return Err(format!("{context}: music must be a string"));
    };
    validate_music_path(music, context)?;
    Ok(Some(music.clone()))
}

fn validate_music_path(music: &str, context: &str) -> Result<(), String> {
    if music.as_bytes().get(1) == Some(&b':') || !is_relative_path_with_extension(music, "ogg") {
        return Err(format!(
            "{context}: music must be an assets-relative .ogg path without backslashes or '..'"
        ));
    }
    Ok(())
}

fn is_relative_path_with_extension(value: &str, extension: &str) -> bool {
    let path = Path::new(value);
    !value.contains('\\')
        && path.extension().is_some_and(|actual| actual == extension)
        && path
            .components()
            .all(|component| matches!(component, PathComponent::Normal(_) | PathComponent::CurDir))
}

fn character_property(
    properties: &tiled::Properties,
    context: &str,
) -> Result<CharacterKind, String> {
    match string_property(properties, "character", context)?.as_str() {
        "witch" => Ok(CharacterKind::Witch),
        "druid" => Ok(CharacterKind::Druid),
        value => Err(format!("{context}: unsupported character {value}")),
    }
}

fn ability_property(properties: &tiled::Properties, context: &str) -> Result<AbilityKind, String> {
    match string_property(properties, "color", context)?.as_str() {
        "red" => Ok(AbilityKind::RedFireball),
        "blue" => Ok(AbilityKind::BlueFireball),
        value => Err(format!("{context}: unsupported barrier color {value}")),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;

    use bevy::prelude::Vec2;
    use bevy_ecs_tiled::tiled::{Properties, PropertyValue};

    use super::{
        CollisionGeometry, GroundTerrain, LevelDefinition, LevelObject, LevelRegistry, WorldRect,
        music_property, safe_player_position,
    };
    use crate::model::{AbilityKind, CharacterKind, LevelId, StableObjectId};
    use crate::world::terrain::TerrainId;

    fn production_path_exists(
        geometry: &CollisionGeometry,
        character: CharacterKind,
        start: Vec2,
        target: WorldRect,
        removed_barriers: &[StableObjectId],
    ) -> bool {
        const STEP: f32 = 8.0;
        let Some(bounds) = geometry.bounds else {
            return false;
        };
        let half_extents = Vec2::splat(16.0);
        let min = bounds.min + half_extents;
        let max = bounds.max - half_extents;
        let columns = ((max.x - min.x) / STEP).round() as usize + 1;
        let rows = ((max.y - min.y) / STEP).round() as usize + 1;
        let inside = |point: Vec2, rect: WorldRect| {
            point.x > rect.min.x
                && point.x < rect.max.x
                && point.y > rect.min.y
                && point.y < rect.max.y
        };
        let expanded = |rect: WorldRect| WorldRect {
            min: rect.min - half_extents,
            max: rect.max + half_extents,
        };
        let mut walkable = vec![false; columns * rows];
        for row in 0..rows {
            for column in 0..columns {
                let point = min + Vec2::new(column as f32 * STEP, row as f32 * STEP);
                let blocked = geometry
                    .solids
                    .iter()
                    .any(|solid| inside(point, expanded(*solid)))
                    || geometry.barriers.iter().any(|barrier| {
                        !removed_barriers.contains(&barrier.id)
                            && inside(point, expanded(barrier.bounds))
                    })
                    || geometry.traversals.iter().any(|traversal| {
                        traversal.allowed_character != character
                            && inside(point, expanded(traversal.bounds))
                    });
                walkable[row * columns + column] = !blocked;
            }
        }

        let start_column = ((start.x - min.x) / STEP).round() as usize;
        let start_row = ((start.y - min.y) / STEP).round() as usize;
        if start_column >= columns || start_row >= rows {
            return false;
        }
        let start_point = min + Vec2::new(start_column as f32 * STEP, start_row as f32 * STEP);
        if start.distance(start_point) > 0.01 {
            return false;
        }
        let start_index = start_row * columns + start_column;
        if !walkable[start_index] {
            return false;
        }

        let target = expanded(target);
        let mut visited = vec![false; walkable.len()];
        let mut queue = VecDeque::from([start_index]);
        visited[start_index] = true;
        while let Some(index) = queue.pop_front() {
            let column = (index % columns) as isize;
            let row = (index / columns) as isize;
            let point = min + Vec2::new(column as f32 * STEP, row as f32 * STEP);
            if inside(point, target) {
                return true;
            }
            for (dx, dy) in [
                (-1, -1),
                (0, -1),
                (1, -1),
                (-1, 0),
                (1, 0),
                (-1, 1),
                (0, 1),
                (1, 1),
            ] {
                let next_column = column + dx;
                let next_row = row + dy;
                if next_column < 0
                    || next_column >= columns as isize
                    || next_row < 0
                    || next_row >= rows as isize
                {
                    continue;
                }
                let next_index = next_row as usize * columns + next_column as usize;
                if visited[next_index] || !walkable[next_index] {
                    continue;
                }
                if dx != 0 && dy != 0 {
                    let horizontal = row as usize * columns + next_column as usize;
                    let vertical = next_row as usize * columns + column as usize;
                    if !walkable[horizontal] || !walkable[vertical] {
                        continue;
                    }
                }
                visited[next_index] = true;
                queue.push_back(next_index);
            }
        }
        false
    }

    #[test]
    fn parses_level_properties_objects_and_registry_references() {
        let path = "assets/fixtures/level-schema.tmx";
        let level = LevelDefinition::load(path).expect("schema fixture should parse");

        assert_eq!(level.id, LevelId::new(7));
        assert_eq!(level.size_tiles, bevy::prelude::UVec2::new(32, 18));
        assert_eq!(level.initial_preset.as_str(), "intro_default");
        assert_eq!(level.time_limit_seconds, Some(90));
        let expected_terrain: Vec<_> = TerrainId::ALL
            .into_iter()
            .enumerate()
            .map(|(x, id)| GroundTerrain {
                tile_position: bevy::prelude::UVec2::new(x as u32, 0),
                id,
            })
            .collect();
        assert_eq!(level.ground_terrain, expected_terrain);
        assert!(level.objects.iter().any(|object| matches!(
            object,
            LevelObject::OverlapTrigger { feature_id, .. } if feature_id.as_str() == "invert_controls"
        )));
        assert!(level.objects.iter().any(|object| matches!(
            object,
            LevelObject::OverlapTrigger { feature_id, .. } if feature_id.as_str() == "swap_abilities"
        )));
        assert!(level.objects.iter().any(|object| matches!(
            object,
            LevelObject::Barrier {
                color: AbilityKind::RedFireball,
                ..
            }
        )));
        assert!(level.objects.iter().any(|object| matches!(
            object,
            LevelObject::Destructible {
                id,
                color: AbilityKind::BlueFireball,
                ..
            } if id.object() == 15
        )));
        assert!(level.objects.iter().any(|object| matches!(
            object,
            LevelObject::Traversal {
                character: CharacterKind::Druid,
                ..
            }
        )));

        let registry = LevelRegistry::load([path]).expect("level should enter registry");
        assert!(registry.get(LevelId::new(7)).is_some());
    }

    #[test]
    fn door_fixture_parses_both_colors_and_all_linked_buttons() {
        let level =
            LevelDefinition::load_validated("assets/fixtures/doors.tmx", &[], &["intro_default"])
                .expect("door fixture should validate");
        let colors: Vec<_> = level
            .objects
            .iter()
            .filter_map(|object| match object {
                LevelObject::Door { id, color, .. } => Some((id.object(), *color)),
                _ => None,
            })
            .collect();
        assert_eq!(
            colors,
            [
                (7, AbilityKind::RedFireball),
                (8, AbilityKind::BlueFireball)
            ]
        );
        let red_door = StableObjectId::new(level.id, 7);
        assert_eq!(
            level
                .objects
                .iter()
                .filter(|object| matches!(object, LevelObject::Button { door_id, .. } if *door_id == red_door))
                .count(),
            2
        );
        assert_eq!(level.collision_geometry().doors.len(), 2);
    }

    #[test]
    fn button_door_reference_must_resolve_to_a_door_in_the_same_map() {
        let mut level =
            LevelDefinition::load("assets/fixtures/doors.tmx").expect("door fixture should parse");
        let LevelObject::Button { door_id, .. } = level
            .objects
            .iter_mut()
            .find(|object| object.id().object() == 9)
            .unwrap()
        else {
            unreachable!();
        };
        *door_id = StableObjectId::new(LevelId::new(89), 7);

        let error = level
            .validate(&[], &["intro_default"])
            .expect_err("cross-map door references must fail validation");
        assert!(
            error.contains("assets/fixtures/doors.tmx object 9"),
            "{error}"
        );
        assert!(
            error.contains("door_id 7 does not reference a Door in this map"),
            "{error}"
        );
    }

    #[test]
    fn centered_conversion_matches_known_map_corners_and_spawns() {
        let level = LevelDefinition::load("assets/fixtures/level-schema.tmx")
            .expect("schema fixture should parse");

        let witch_spawn = level.objects.iter().find_map(|object| match object {
            LevelObject::Spawn {
                character: CharacterKind::Witch,
                position,
                ..
            } => Some(*position),
            _ => None,
        });
        let druid_spawn = level.objects.iter().find_map(|object| match object {
            LevelObject::Spawn {
                character: CharacterKind::Druid,
                position,
                ..
            } => Some(*position),
            _ => None,
        });

        assert_eq!(witch_spawn, Some(Vec2::new(-464.0, 272.0)));
        assert_eq!(druid_spawn, Some(Vec2::new(496.0, -272.0)));

        let solid = level.objects.iter().find_map(|object| match object {
            LevelObject::Solid { bounds, .. } => Some(*bounds),
            _ => None,
        });
        let solid = solid.expect("fixture has a solid corner rectangle");
        assert_eq!(solid.min, Vec2::new(-512.0, 256.0));
        assert_eq!(solid.max, Vec2::new(-480.0, 288.0));
    }

    #[test]
    fn collision_geometry_uses_centered_map_bounds_and_authored_solids() {
        let level = LevelDefinition::load("assets/fixtures/level-schema.tmx")
            .expect("schema fixture should parse");
        let geometry = level.collision_geometry();

        assert_eq!(
            geometry.bounds,
            Some(WorldRect {
                min: Vec2::new(-512.0, -288.0),
                max: Vec2::new(512.0, 288.0),
            })
        );
        assert_eq!(geometry.solids.len(), 1);
        assert_eq!(geometry.solids[0].min, Vec2::new(-512.0, 256.0));
        assert_eq!(geometry.solids[0].max, Vec2::new(-480.0, 288.0));
        assert_eq!(geometry.barriers.len(), 2);
        assert_eq!(geometry.barriers[0].color, AbilityKind::RedFireball);
        assert_eq!(geometry.barriers[1].color, AbilityKind::BlueFireball);
        assert_eq!(geometry.traversals.len(), 2);
        assert!(
            geometry
                .traversals
                .iter()
                .any(|traversal| { traversal.allowed_character == CharacterKind::Witch })
        );
        assert!(
            geometry
                .traversals
                .iter()
                .any(|traversal| { traversal.allowed_character == CharacterKind::Druid })
        );
    }

    #[test]
    fn spawn_validation_treats_barriers_as_solid_geometry() {
        let barrier = LevelObject::Barrier {
            id: StableObjectId::new(LevelId::new(1), 5),
            color: AbilityKind::RedFireball,
            bounds: WorldRect {
                min: Vec2::ZERO,
                max: Vec2::splat(32.0),
            },
        };

        assert!(!safe_player_position(
            Vec2::ZERO,
            Vec2::splat(-100.0),
            Vec2::splat(100.0),
            std::slice::from_ref(&barrier),
        ));
        assert!(safe_player_position(
            Vec2::new(-32.0, 0.0),
            Vec2::splat(-100.0),
            Vec2::splat(100.0),
            &[barrier],
        ));
    }

    #[test]
    fn level_001_has_safe_spawns_goal_and_red_destructible() {
        let level = LevelDefinition::load_validated(
            "assets/levels/level-001.tmx",
            &["invert_controls", "swap_abilities"],
            &["intro_default"],
        )
        .expect("production level should satisfy the co-op schema");
        let geometry = level.collision_geometry();
        let spawns: Vec<_> = level
            .objects
            .iter()
            .filter_map(|object| match object {
                LevelObject::Spawn { position, .. } => Some(*position),
                _ => None,
            })
            .collect();
        let goal = level.objects.iter().find_map(|object| match object {
            LevelObject::Goal {
                bounds,
                destination,
                ..
            } => Some((*bounds, destination.as_deref())),
            _ => None,
        });

        assert_eq!(level.id, LevelId::new(8));
        assert_eq!(level.size_tiles, bevy::prelude::UVec2::new(32, 40));
        assert_eq!(spawns.len(), 2);
        assert!(spawns.iter().all(|position| position.y < 0.0));
        assert!((spawns[0].y - spawns[1].y).abs() < 0.001);
        let (goal_bounds, goal_destination) = goal.unwrap();
        let goal_size = goal_bounds.max - goal_bounds.min;
        assert!(goal_bounds.min.y > 500.0);
        assert!(goal_size.x >= 64.0 && goal_size.y >= 32.0);
        assert_eq!(goal_destination, Some("level-002.tmx"));
        assert_eq!(geometry.solids.len(), 20);
        assert_eq!(
            geometry
                .barriers
                .iter()
                .map(|barrier| barrier.id.object())
                .collect::<std::collections::BTreeSet<_>>(),
            [42, 45, 46, 47].into_iter().collect()
        );
        assert!(geometry.traversals.is_empty());
        assert!(
            level
                .objects
                .iter()
                .any(|object| matches!(object, LevelObject::Destructible { id, color: AbilityKind::RedFireball, .. } if id.object() == 42))
        );
        assert_eq!(
            geometry.bounds,
            Some(WorldRect {
                min: Vec2::new(-512.0, -640.0),
                max: Vec2::new(512.0, 640.0),
            })
        );
    }

    #[test]
    fn level_001_lets_both_characters_reach_goal() {
        let level = LevelDefinition::load_validated(
            "assets/levels/level-001.tmx",
            &["invert_controls", "swap_abilities"],
            &["intro_default"],
        )
        .expect("production level should satisfy the co-op schema");
        let mut geometry = level.collision_geometry();
        let stone = level
            .objects
            .iter()
            .find_map(|object| match object {
                LevelObject::Destructible {
                    id,
                    color: AbilityKind::RedFireball,
                    ..
                } => Some(*id),
                _ => None,
            })
            .expect("red destructible on the approach");
        let spawn = |character| {
            level
                .objects
                .iter()
                .find_map(|object| match object {
                    LevelObject::Spawn {
                        character: authored_character,
                        position,
                        ..
                    } if *authored_character == character => Some(*position),
                    _ => None,
                })
                .unwrap()
        };
        let goal = level
            .objects
            .iter()
            .find_map(|object| match object {
                LevelObject::Goal { bounds, .. } => Some(*bounds),
                _ => None,
            })
            .unwrap();
        let witch_spawn = spawn(CharacterKind::Witch);
        let druid_spawn = spawn(CharacterKind::Druid);
        let witch_goal = goal.min + Vec2::new(16.0, 16.0);
        let druid_goal = goal.min + Vec2::new(48.0, 16.0);
        let point = |position| WorldRect {
            min: position,
            max: position,
        };

        assert_eq!(level.initial_preset.as_str(), "intro_default");
        for (character, start) in [
            (CharacterKind::Witch, witch_spawn),
            (CharacterKind::Druid, druid_spawn),
        ] {
            assert!(production_path_exists(
                &geometry,
                character,
                start,
                goal,
                &[stone],
            ));
        }
        geometry.barriers.retain(|barrier| barrier.id != stone);
        assert!(production_path_exists(
            &geometry,
            CharacterKind::Witch,
            witch_goal,
            point(witch_spawn),
            &[],
        ));
        assert!(production_path_exists(
            &geometry,
            CharacterKind::Druid,
            druid_goal,
            point(druid_spawn),
            &[],
        ));
        assert!(witch_goal.distance(druid_goal) >= 32.0);
        for player in [witch_goal, druid_goal] {
            assert!(player.x - 16.0 >= goal.min.x);
            assert!(player.x + 16.0 <= goal.max.x);
            assert!(player.y - 16.0 >= goal.min.y);
            assert!(player.y + 16.0 <= goal.max.y);
        }
    }

    #[test]
    fn numbered_production_maps_validate_with_unique_ids() {
        let maps = [
            ("assets/levels/level-002.tmx", 9, 40, Some("level-003.tmx")),
            ("assets/levels/level-003.tmx", 10, 40, Some("level-004.tmx")),
            ("assets/levels/level-004.tmx", 11, 44, None),
        ];

        for (path, level_id, height, destination) in maps {
            let level = LevelDefinition::load_validated(
                path,
                &["invert_controls", "swap_abilities"],
                &["intro_default"],
            )
            .unwrap_or_else(|error| panic!("{path}: {error}"));

            assert_eq!(level.id, LevelId::new(level_id));
            assert_eq!(level.size_tiles, bevy::prelude::UVec2::new(32, height));
            assert_eq!(
                level.objects.iter().find_map(|object| match object {
                    LevelObject::Goal { destination, .. } => destination.as_deref(),
                    _ => None,
                }),
                destination
            );
            assert_eq!(
                level
                    .objects
                    .iter()
                    .filter(|object| matches!(object, LevelObject::Spawn { .. }))
                    .count(),
                2
            );
            assert_eq!(
                level
                    .objects
                    .iter()
                    .filter(|object| matches!(object, LevelObject::Goal { .. }))
                    .count(),
                1
            );
        }
    }

    #[test]
    fn goal_destinations_may_be_absent_or_multiple_but_must_be_safe_relative_tmx_paths() {
        let features = ["invert_controls", "swap_abilities"];
        let presets = ["intro_default"];
        let mut level =
            LevelDefinition::load_validated("assets/levels/level-001.tmx", &features, &presets)
                .expect("the first production map should have a valid next destination");
        let (bounds, first_goal_id) = level
            .objects
            .iter()
            .find_map(|object| match object {
                LevelObject::Goal { id, bounds, .. } => Some((*bounds, *id)),
                _ => None,
            })
            .unwrap();

        level.objects.push(LevelObject::Goal {
            id: StableObjectId::new(level.id, 1000),
            bounds,
            destination: None,
        });
        level.validate(&features, &presets).unwrap();

        if let Some(LevelObject::Goal { destination, .. }) = level
            .objects
            .iter_mut()
            .find(|object| object.id().object() == first_goal_id.object())
        {
            *destination = Some("../outside.tmx".into());
        }
        assert!(
            level
                .validate(&features, &presets)
                .unwrap_err()
                .contains("relative .tmx path without '..'")
        );
    }

    #[test]
    fn absolute_paths_are_rejected_and_registry_ids_do_not_overwrite() {
        assert!(
            LevelDefinition::load("/absolute/level.tmx")
                .expect_err("absolute paths are not asset paths")
                .contains("must be relative")
        );
        assert!(
            LevelRegistry::load([
                "assets/fixtures/level-schema.tmx",
                "assets/fixtures/level-schema.tmx"
            ])
            .expect_err("duplicate IDs must not overwrite")
            .contains("duplicate level_id 7")
        );
    }

    #[test]
    fn validated_fixture_and_negative_fixtures_report_actionable_errors() {
        let features = ["invert_controls", "swap_abilities"];
        let presets = ["intro_default"];
        LevelDefinition::load_validated("assets/fixtures/level-schema.tmx", &features, &presets)
            .expect("valid schema fixture should pass preflight");

        let cases = [
            ("duplicate-spawn", "object 12", "duplicate Witch spawn"),
            (
                "unknown-feature",
                "object 5",
                "unknown feature_id 'not_registered'",
            ),
            ("invalid-bounds", "object 8", "outside map bounds"),
        ];
        for (fixture, object, diagnostic) in cases {
            let path = format!("assets/fixtures/invalid/{fixture}.tmx");
            let error = LevelDefinition::load_validated(&path, &features, &presets)
                .expect_err("invalid fixture must fail before it can become a level");
            assert!(error.contains(&path), "{error}");
            assert!(error.contains(object), "{error}");
            assert!(error.contains(diagnostic), "{error}");
        }

        let error = LevelDefinition::load_validated(
            "assets/fixtures/invalid/missing-asset.tmx",
            &features,
            &presets,
        )
        .expect_err("missing external tileset must fail to load");
        assert!(error.contains("missing-asset.tmx"), "{error}");
    }

    #[test]
    fn removed_checkpoint_and_respawn_classes_are_rejected() {
        for (class, path) in [
            (
                "Checkpoint",
                "assets/fixtures/invalid/removed-checkpoint.tmx",
            ),
            ("Respawn", "assets/fixtures/invalid/removed-respawn.tmx"),
        ] {
            let error = LevelDefinition::load(path).unwrap_err();
            assert!(
                error.contains(&format!("object 1: unsupported class {class} on Gameplay")),
                "{error}"
            );
        }
    }

    #[test]
    fn production_maps_declare_a_time_limit_and_bad_values_are_rejected() {
        for path in [
            "assets/levels/level-001.tmx",
            "assets/levels/level-002.tmx",
            "assets/levels/level-003.tmx",
            "assets/levels/level-004.tmx",
        ] {
            let level = LevelDefinition::load(path).unwrap_or_else(|error| panic!("{error}"));
            assert!(level.time_limit_seconds.is_some(), "{path}");
        }

        let path = "assets/fixtures/invalid/invalid-time-limit.tmx";
        let error = LevelDefinition::load(path).expect_err("zero time limit must be rejected");
        assert!(
            error.contains("time_limit_seconds must be a positive integer"),
            "{error}"
        );
    }

    #[test]
    fn music_property_is_optional_and_validated() {
        let silent = LevelDefinition::load("assets/fixtures/level-schema.tmx")
            .expect("schema fixture should parse");
        assert_eq!(silent.music_path, None);
        let mut music =
            LevelDefinition::load_validated("assets/fixtures/doors.tmx", &[], &["intro_default"])
                .expect("doors fixture should validate");
        assert_eq!(
            music.music_path.as_deref(),
            Some("audio/forest_frolic_loop.ogg")
        );
        music.music_path = Some("../assets/audio/forest_frolic_loop.ogg".into());
        let error = music.validate(&[], &["intro_default"]).unwrap_err();
        assert!(
            error.starts_with(
                "assets/fixtures/doors.tmx: music must be an assets-relative .ogg path"
            ),
            "{error}"
        );

        let mut properties = Properties::new();
        properties.insert("music".into(), PropertyValue::IntValue(1));
        assert_eq!(
            music_property(&properties, "map.tmx").unwrap_err(),
            "map.tmx: music must be a string"
        );

        for bad in [
            "",
            "  ",
            "/audio/track.ogg",
            "C:/audio/track.ogg",
            "../track.ogg",
            "audio/../track.ogg",
            "audio\\track.ogg",
            "audio/track.mp3",
            "audio/track",
        ] {
            properties.insert("music".into(), PropertyValue::StringValue(bad.into()));
            let error = music_property(&properties, "map.tmx").expect_err(bad);
            assert!(
                error.starts_with("map.tmx: music must be an assets-relative .ogg path"),
                "{error}"
            );
        }
    }

    #[test]
    fn production_maps_set_music_and_missing_music_files_are_rejected() {
        let features = ["invert_controls", "swap_abilities"];
        let presets = ["intro_default"];
        for (path, music) in [
            (
                "assets/levels/level-001.tmx",
                "audio/forest_frolic_loop.ogg",
            ),
            ("assets/levels/level-002.tmx", "audio/dirty_shoes_blues.ogg"),
            ("assets/levels/level-003.tmx", "audio/breath.ogg"),
            ("assets/levels/level-004.tmx", "audio/make_love.ogg"),
        ] {
            let level = LevelDefinition::load_validated(path, &features, &presets)
                .unwrap_or_else(|error| panic!("{error}"));
            assert_eq!(level.music_path.as_deref(), Some(music), "{path}");
        }

        let path = "assets/fixtures/invalid/missing-music.tmx";
        let error = LevelDefinition::load_validated(path, &features, &presets)
            .expect_err("a music file that does not exist must be rejected");
        assert!(error.contains(path), "{error}");
        assert!(error.contains("audio/does-not-exist.ogg"), "{error}");
    }
}
