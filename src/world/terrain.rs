use std::{
    collections::BTreeMap,
    path::{Component, Path},
};

use bevy::prelude::*;

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum TerrainId {
    Grass,
    MossyGrass,
    DarkGrass,
    Mud,
    Water,
    Dirt,
    Bog,
    LeafLitter,
    Lichen,
    MixedGround,
}

impl TerrainId {
    pub const ALL: [Self; 10] = [
        Self::Grass,
        Self::MossyGrass,
        Self::DarkGrass,
        Self::Mud,
        Self::Water,
        Self::Dirt,
        Self::Bog,
        Self::LeafLitter,
        Self::Lichen,
        Self::MixedGround,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Grass => "grass",
            Self::MossyGrass => "mossy_grass",
            Self::DarkGrass => "dark_grass",
            Self::Mud => "mud",
            Self::Water => "water",
            Self::Dirt => "dirt",
            Self::Bog => "bog",
            Self::LeafLitter => "leaf_litter",
            Self::Lichen => "lichen",
            Self::MixedGround => "mixed_ground",
        }
    }

    pub fn parse(identifier: &str) -> Result<Self, String> {
        Self::ALL
            .into_iter()
            .find(|terrain| terrain.as_str() == identifier)
            .ok_or_else(|| {
                let known = Self::ALL
                    .into_iter()
                    .map(Self::as_str)
                    .collect::<Vec<_>>()
                    .join(", ");
                format!(
                    "unknown visual terrain identifier '{identifier}'; known identifiers: {known}"
                )
            })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TerrainTextureDefinition {
    pub asset_path: String,
    pub repetition_scale: f32,
    pub brightness: f32,
    pub transition_width: f32,
    pub compatible_secondary_terrains: Vec<TerrainId>,
}

#[derive(Resource, Clone, Debug)]
pub struct TerrainTextureRegistry {
    fallback: TerrainId,
    entries: BTreeMap<TerrainId, TerrainTextureDefinition>,
}

pub struct TerrainResolution<'a> {
    pub terrain: TerrainId,
    pub definition: &'a TerrainTextureDefinition,
    pub diagnostic: Option<String>,
}

impl Default for TerrainTextureRegistry {
    fn default() -> Self {
        let entries = [
            (
                TerrainId::Grass,
                definition(
                    "tiles/clover-ground-001.png",
                    0.15,
                    &[
                        TerrainId::MossyGrass,
                        TerrainId::DarkGrass,
                        TerrainId::Dirt,
                        TerrainId::LeafLitter,
                    ],
                ),
            ),
            (
                TerrainId::MossyGrass,
                definition(
                    "tiles/mossy-meadow-grass-001.png",
                    0.18,
                    &[TerrainId::Grass, TerrainId::Bog, TerrainId::Lichen],
                ),
            ),
            (
                TerrainId::DarkGrass,
                definition(
                    "tiles/shadowed-grass-001.png",
                    0.18,
                    &[
                        TerrainId::Grass,
                        TerrainId::MossyGrass,
                        TerrainId::LeafLitter,
                    ],
                ),
            ),
            (
                TerrainId::Mud,
                definition(
                    "tiles/bog-mud-001.png",
                    0.2,
                    &[TerrainId::Dirt, TerrainId::Bog, TerrainId::Water],
                ),
            ),
            (
                TerrainId::Water,
                definition(
                    "tiles/clear-shallow-water-001.png",
                    0.12,
                    &[TerrainId::Mud, TerrainId::Bog],
                ),
            ),
            (
                TerrainId::Dirt,
                definition(
                    "tiles/loamy-garden-earth-001.png",
                    0.18,
                    &[TerrainId::Grass, TerrainId::Mud, TerrainId::LeafLitter],
                ),
            ),
            (
                TerrainId::Bog,
                definition(
                    "tiles/mossy-bog-mat-001.png",
                    0.22,
                    &[
                        TerrainId::Mud,
                        TerrainId::Water,
                        TerrainId::MossyGrass,
                        TerrainId::Lichen,
                    ],
                ),
            ),
            (
                TerrainId::LeafLitter,
                definition(
                    "tiles/brown-leaf-litter-001.png",
                    0.2,
                    &[TerrainId::Grass, TerrainId::DarkGrass, TerrainId::Dirt],
                ),
            ),
            (
                TerrainId::Lichen,
                definition(
                    "tiles/damp-emerald-lichen-001.png",
                    0.2,
                    &[TerrainId::MossyGrass, TerrainId::Bog, TerrainId::DarkGrass],
                ),
            ),
            (
                TerrainId::MixedGround,
                definition(
                    "tiles/grass-to-dirt-001.png",
                    0.3,
                    &[TerrainId::Grass, TerrainId::Dirt],
                ),
            ),
        ]
        .into_iter()
        .collect();

        Self {
            fallback: TerrainId::Grass,
            entries,
        }
    }
}

impl TerrainTextureRegistry {
    pub const fn fallback_id(&self) -> TerrainId {
        self.fallback
    }

    pub fn entry(&self, terrain: TerrainId) -> Option<&TerrainTextureDefinition> {
        self.entries.get(&terrain)
    }

    pub fn register(
        &mut self,
        terrain: TerrainId,
        definition: TerrainTextureDefinition,
    ) -> Option<TerrainTextureDefinition> {
        self.entries.insert(terrain, definition)
    }

    pub fn resolve<'a>(&'a self, identifier: &str, asset_root: &Path) -> TerrainResolution<'a> {
        let fallback = self
            .entries
            .get(&self.fallback)
            .expect("the registry always contains its fallback terrain");
        let fallback_path = asset_root.join(&fallback.asset_path);

        let requested = match TerrainId::parse(identifier) {
            Ok(terrain) => terrain,
            Err(error) => {
                return TerrainResolution {
                    terrain: self.fallback,
                    definition: fallback,
                    diagnostic: Some(format!(
                        "{error}; using fallback '{}'.{}",
                        self.fallback.as_str(),
                        missing_fallback_suffix(&fallback_path)
                    )),
                };
            }
        };

        let Some(definition) = self.entries.get(&requested) else {
            return TerrainResolution {
                terrain: self.fallback,
                definition: fallback,
                diagnostic: Some(format!(
                    "visual terrain '{}' has no registry entry; using fallback '{}'.{}",
                    requested.as_str(),
                    self.fallback.as_str(),
                    missing_fallback_suffix(&fallback_path)
                )),
            };
        };

        let requested_path = asset_root.join(&definition.asset_path);
        if requested_path.is_file() {
            return TerrainResolution {
                terrain: requested,
                definition,
                diagnostic: None,
            };
        }

        TerrainResolution {
            terrain: self.fallback,
            definition: fallback,
            diagnostic: Some(format!(
                "texture for visual terrain '{}' was not found at '{}'; using fallback '{}'.{}",
                requested.as_str(),
                requested_path.display(),
                self.fallback.as_str(),
                missing_fallback_suffix(&fallback_path)
            )),
        }
    }

    pub fn validate(&self, asset_root: &Path) -> Vec<String> {
        let mut diagnostics = Vec::new();

        for terrain in TerrainId::ALL {
            let Some(definition) = self.entries.get(&terrain) else {
                diagnostics.push(format!(
                    "visual terrain '{}' has no registry entry",
                    terrain.as_str()
                ));
                continue;
            };

            let path = Path::new(&definition.asset_path);
            if definition.asset_path.is_empty()
                || path.is_absolute()
                || path
                    .components()
                    .any(|component| matches!(component, Component::ParentDir | Component::RootDir))
            {
                diagnostics.push(format!(
                    "visual terrain '{}' has an invalid asset path '{}'; use a path relative to the Bevy assets directory",
                    terrain.as_str(),
                    definition.asset_path
                ));
            } else if !asset_root.join(path).is_file() {
                diagnostics.push(format!(
                    "texture for visual terrain '{}' was not found at '{}'; restore the file or correct the registry path",
                    terrain.as_str(),
                    asset_root.join(path).display()
                ));
            }

            if !definition.repetition_scale.is_finite() || definition.repetition_scale <= 0.0 {
                diagnostics.push(format!(
                    "visual terrain '{}' has invalid repetition scale {}; use a finite value greater than zero",
                    terrain.as_str(),
                    definition.repetition_scale
                ));
            }
            if !definition.brightness.is_finite() || definition.brightness < 0.0 {
                diagnostics.push(format!(
                    "visual terrain '{}' has invalid brightness {}; use a finite value of zero or greater",
                    terrain.as_str(),
                    definition.brightness
                ));
            }
            if !definition.transition_width.is_finite()
                || !(0.0..=1.0).contains(&definition.transition_width)
            {
                diagnostics.push(format!(
                    "visual terrain '{}' has invalid transition width {}; use a value from zero to one",
                    terrain.as_str(),
                    definition.transition_width
                ));
            }

            for secondary in &definition.compatible_secondary_terrains {
                if *secondary == terrain {
                    diagnostics.push(format!(
                        "visual terrain '{}' lists itself as a compatible secondary terrain",
                        terrain.as_str()
                    ));
                } else if !self.entries.contains_key(secondary) {
                    diagnostics.push(format!(
                        "visual terrain '{}' lists '{}' as a secondary terrain, but that terrain has no registry entry",
                        terrain.as_str(),
                        secondary.as_str()
                    ));
                }
            }
        }

        if !self.entries.contains_key(&self.fallback) {
            diagnostics.push(format!(
                "fallback visual terrain '{}' has no registry entry",
                self.fallback.as_str()
            ));
        } else {
            let fallback = self.entries.get(&self.fallback).unwrap();
            let fallback_path = asset_root.join(&fallback.asset_path);
            if !fallback_path.is_file() {
                diagnostics.push(format!(
                    "fallback texture for visual terrain '{}' is missing at '{}'; restore the file before rendering terrain",
                    self.fallback.as_str(),
                    fallback_path.display()
                ));
            }
        }

        diagnostics
    }
}

fn definition(
    asset_path: &str,
    transition_width: f32,
    compatible_secondary_terrains: &[TerrainId],
) -> TerrainTextureDefinition {
    TerrainTextureDefinition {
        asset_path: asset_path.into(),
        repetition_scale: 1.0,
        brightness: 1.0,
        transition_width,
        compatible_secondary_terrains: compatible_secondary_terrains.into(),
    }
}

fn missing_fallback_suffix(path: &Path) -> String {
    if path.is_file() {
        String::new()
    } else {
        format!(
            " The fallback texture is also missing at '{}'; restore it before terrain rendering.",
            path.display()
        )
    }
}

pub struct TerrainTextureRegistryPlugin;

impl Plugin for TerrainTextureRegistryPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TerrainTextureRegistry>()
            .add_systems(Startup, report_registry_diagnostics);
    }
}

fn report_registry_diagnostics(registry: Res<TerrainTextureRegistry>) {
    for diagnostic in registry.validate(Path::new("assets")) {
        warn!("Terrain texture registry: {diagnostic}");
    }
}

#[cfg(test)]
mod tests {
    use std::{fs, path::PathBuf};

    use super::*;

    fn assets_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("assets")
    }

    #[test]
    fn default_registry_maps_all_stable_ids_to_the_supplied_textures() {
        let registry = TerrainTextureRegistry::default();
        let expected = [
            (TerrainId::Grass, "tiles/clover-ground-001.png"),
            (TerrainId::MossyGrass, "tiles/mossy-meadow-grass-001.png"),
            (TerrainId::DarkGrass, "tiles/shadowed-grass-001.png"),
            (TerrainId::Mud, "tiles/bog-mud-001.png"),
            (TerrainId::Water, "tiles/clear-shallow-water-001.png"),
            (TerrainId::Dirt, "tiles/loamy-garden-earth-001.png"),
            (TerrainId::Bog, "tiles/mossy-bog-mat-001.png"),
            (TerrainId::LeafLitter, "tiles/brown-leaf-litter-001.png"),
            (TerrainId::Lichen, "tiles/damp-emerald-lichen-001.png"),
            (TerrainId::MixedGround, "tiles/grass-to-dirt-001.png"),
        ];

        assert_eq!(registry.entries.len(), TerrainId::ALL.len());
        for (terrain, path) in expected {
            assert_eq!(registry.entry(terrain).unwrap().asset_path, path);
            assert_eq!(TerrainId::parse(terrain.as_str()), Ok(terrain));
        }
    }

    #[test]
    fn built_in_registry_and_assets_validate_cleanly() {
        let registry = TerrainTextureRegistry::default();

        assert!(registry.validate(&assets_root()).is_empty());
    }

    #[test]
    fn visual_parameters_are_configurable_per_terrain() {
        let mut registry = TerrainTextureRegistry::default();
        let mut grass = registry.entry(TerrainId::Grass).unwrap().clone();
        grass.repetition_scale = 1.5;
        grass.brightness = 0.9;
        grass.transition_width = 0.25;
        grass.compatible_secondary_terrains = vec![TerrainId::Dirt];
        registry.register(TerrainId::Grass, grass);

        let configured = registry.entry(TerrainId::Grass).unwrap();
        assert_eq!(configured.repetition_scale, 1.5);
        assert_eq!(configured.brightness, 0.9);
        assert_eq!(configured.transition_width, 0.25);
        assert_eq!(configured.compatible_secondary_terrains, [TerrainId::Dirt]);
    }

    #[test]
    fn unknown_identifier_has_actionable_diagnostic_and_uses_grass_fallback() {
        let registry = TerrainTextureRegistry::default();
        let resolution = registry.resolve("lava", &assets_root());

        assert_eq!(resolution.terrain, TerrainId::Grass);
        assert_eq!(
            resolution.definition.asset_path,
            "tiles/clover-ground-001.png"
        );
        let diagnostic = resolution.diagnostic.unwrap();
        assert!(diagnostic.contains("unknown visual terrain identifier 'lava'"));
        assert!(diagnostic.contains("known identifiers:"));
        assert!(diagnostic.contains("using fallback 'grass'"));
    }

    #[test]
    fn missing_texture_has_actionable_diagnostic_and_uses_available_grass_fallback() {
        let registry = TerrainTextureRegistry::default();
        let temp_root = std::env::temp_dir().join(format!(
            "feature-labyrinth-terrain-{}-missing-texture",
            std::process::id()
        ));
        let tile_dir = temp_root.join("tiles");
        let _ = fs::remove_dir_all(&temp_root);
        fs::create_dir_all(&tile_dir).unwrap();
        fs::copy(
            assets_root().join("tiles/clover-ground-001.png"),
            tile_dir.join("clover-ground-001.png"),
        )
        .unwrap();

        let resolution = registry.resolve("water", &temp_root);
        fs::remove_dir_all(&temp_root).unwrap();

        assert_eq!(resolution.terrain, TerrainId::Grass);
        assert_eq!(
            resolution.definition.asset_path,
            "tiles/clover-ground-001.png"
        );
        let diagnostic = resolution.diagnostic.unwrap();
        assert!(diagnostic.contains("texture for visual terrain 'water' was not found"));
        assert!(diagnostic.contains("using fallback 'grass'"));
    }

    #[test]
    fn registry_validation_reports_invalid_render_parameters_and_paths() {
        let mut registry = TerrainTextureRegistry::default();
        let mut grass = registry.entry(TerrainId::Grass).unwrap().clone();
        grass.asset_path = "../outside.png".into();
        grass.repetition_scale = 0.0;
        grass.brightness = f32::NAN;
        grass.transition_width = 1.5;
        registry.register(TerrainId::Grass, grass);

        let diagnostics = registry.validate(&assets_root()).join("\n");

        assert!(diagnostics.contains("invalid asset path"));
        assert!(diagnostics.contains("invalid repetition scale"));
        assert!(diagnostics.contains("invalid brightness"));
        assert!(diagnostics.contains("invalid transition width"));
    }

    #[test]
    fn plugin_registers_the_default_registry_and_checks_assets_at_startup() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(TerrainTextureRegistryPlugin);
        app.update();

        let registry = app.world().resource::<TerrainTextureRegistry>();
        assert_eq!(registry.fallback_id(), TerrainId::Grass);
        assert!(registry.validate(&assets_root()).is_empty());
    }
}
