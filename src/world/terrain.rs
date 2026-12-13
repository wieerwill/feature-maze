use std::{
    collections::BTreeMap,
    path::{Component, Path},
};

use bevy::{
    asset::{LoadState, RenderAssetUsages},
    image::{
        ImageAddressMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor,
        TextureFormatPixelInfo,
    },
    prelude::*,
    render::render_resource::{
        Extent3d, TextureDimension, TextureViewDescriptor, TextureViewDimension,
    },
};

use super::level::LevelDefinition;

const TERRAIN_ASSET_MANIFEST: &str = include_str!("../../assets/tiles/terrain-registry.tsv");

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

fn terrain_asset_path(terrain: TerrainId) -> &'static str {
    TERRAIN_ASSET_MANIFEST
        .lines()
        .skip(1)
        .filter_map(|line| line.split_once('\t'))
        .find_map(|(identifier, path)| (identifier == terrain.as_str()).then_some(path))
        .unwrap_or_else(|| {
            panic!(
                "missing asset path for visual terrain '{}'",
                terrain.as_str()
            )
        })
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

#[derive(Resource, Default)]
pub struct TerrainTextureAssets {
    handles: BTreeMap<TerrainId, Handle<Image>>,
    requested: bool,
}

impl TerrainTextureAssets {
    pub fn handle(&self, terrain: TerrainId) -> Option<&Handle<Image>> {
        self.handles.get(&terrain)
    }

    pub(crate) fn load_for_level(
        &mut self,
        definition: &LevelDefinition,
        asset_server: &AssetServer,
        registry: &TerrainTextureRegistry,
    ) {
        if self.requested || definition.ground_terrain.is_empty() {
            return;
        }
        *self = terrain_texture_handles(asset_server, registry);
    }
}

#[derive(Resource, Default)]
pub struct TerrainTextureArray {
    handle: Option<Handle<Image>>,
    error: Option<String>,
}

impl TerrainTextureArray {
    pub fn handle(&self) -> Option<&Handle<Image>> {
        self.handle.as_ref()
    }

    pub fn is_resolved(&self) -> bool {
        self.handle.is_some() || self.error.is_some()
    }
}

fn prepare_terrain_texture_array(
    asset_server: Res<AssetServer>,
    textures: Res<TerrainTextureAssets>,
    images: ResMut<Assets<Image>>,
    mut texture_array: ResMut<TerrainTextureArray>,
) {
    if texture_array.is_resolved() || !textures.requested {
        return;
    }

    let combined = {
        let mut source_images = Vec::with_capacity(TerrainId::ALL.len());
        for terrain in TerrainId::ALL {
            let Some(handle) = textures.handle(terrain) else {
                texture_array.error = Some(format!(
                    "terrain texture '{}' has no image handle",
                    terrain.as_str()
                ));
                break;
            };

            if let Some(LoadState::Failed(error)) = asset_server.get_load_state(handle.id()) {
                texture_array.error = Some(format!(
                    "terrain texture '{}' failed to load: {error}",
                    terrain.as_str()
                ));
                break;
            }

            let Some(image) = images.get(handle) else {
                return;
            };
            source_images.push(image);
        }

        if texture_array.error.is_some() {
            None
        } else {
            match combine_terrain_texture_images(&source_images) {
                Ok(image) => Some(image),
                Err(error) => {
                    texture_array.error = Some(error);
                    None
                }
            }
        }
    };

    if let Some(image) = combined {
        texture_array.handle = Some(images.into_inner().add(image));
    }

    if let Some(error) = &texture_array.error {
        warn!("Terrain texture blending unavailable: {error}");
    }
}

pub(crate) fn combine_terrain_texture_images(images: &[&Image]) -> Result<Image, String> {
    let first = images
        .first()
        .copied()
        .ok_or_else(|| "terrain texture array has no source images".to_owned())?;
    let first_size = first.texture_descriptor.size;
    let first_format = first.texture_descriptor.format;
    let first_bytes = first_format
        .pixel_size()
        .map_err(|error| format!("terrain texture format is unsupported: {error}"))?;

    if images.len() < 2 {
        return Err("terrain texture array needs at least two layers".into());
    }
    if first.texture_descriptor.dimension != TextureDimension::D2
        || first_size.depth_or_array_layers != 1
        || !first_format.is_srgb()
    {
        return Err("terrain source images must be single-layer 2D sRGB textures".into());
    }

    let source_len = first_size.width as usize * first_size.height as usize * first_bytes;
    let mut stacked_data = Vec::with_capacity(source_len * images.len());
    for (index, image) in images.iter().enumerate() {
        if image.texture_descriptor.dimension != TextureDimension::D2
            || image.texture_descriptor.size != first_size
            || image.texture_descriptor.format != first_format
        {
            return Err(format!(
                "terrain source image {index} has a different size or format"
            ));
        }

        let data = image
            .data
            .as_ref()
            .ok_or_else(|| format!("terrain source image {index} has no CPU pixel data"))?;
        if data.len() != source_len {
            return Err(format!(
                "terrain source image {index} has an invalid pixel buffer"
            ));
        }
        stacked_data.extend_from_slice(data);
    }

    let layer_count = u32::try_from(images.len())
        .map_err(|_| "terrain texture array has too many layers".to_owned())?;
    let stacked_height = first_size
        .height
        .checked_mul(layer_count)
        .ok_or_else(|| "terrain texture array height overflows".to_owned())?;
    let mut array = Image::new(
        Extent3d {
            width: first_size.width,
            height: stacked_height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        stacked_data,
        first_format,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    array.sampler = first.sampler.clone();
    array
        .reinterpret_stacked_2d_as_array(layer_count)
        .map_err(|error| format!("could not build terrain texture array: {error}"))?;
    array.texture_view_descriptor = Some(TextureViewDescriptor {
        dimension: Some(TextureViewDimension::D2Array),
        ..default()
    });

    Ok(array)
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
                    terrain_asset_path(TerrainId::Grass),
                    0.4,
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
                    terrain_asset_path(TerrainId::MossyGrass),
                    0.4,
                    &[TerrainId::Grass, TerrainId::Bog, TerrainId::Lichen],
                ),
            ),
            (
                TerrainId::DarkGrass,
                definition(
                    terrain_asset_path(TerrainId::DarkGrass),
                    0.4,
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
                    terrain_asset_path(TerrainId::Mud),
                    0.6,
                    &[TerrainId::Dirt, TerrainId::Bog, TerrainId::Water],
                ),
            ),
            (
                TerrainId::Water,
                definition(
                    terrain_asset_path(TerrainId::Water),
                    0.45,
                    &[TerrainId::Mud, TerrainId::Bog],
                ),
            ),
            (
                TerrainId::Dirt,
                definition(
                    terrain_asset_path(TerrainId::Dirt),
                    0.4,
                    &[TerrainId::Grass, TerrainId::Mud, TerrainId::LeafLitter],
                ),
            ),
            (
                TerrainId::Bog,
                definition(
                    terrain_asset_path(TerrainId::Bog),
                    0.55,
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
                    terrain_asset_path(TerrainId::LeafLitter),
                    0.4,
                    &[TerrainId::Grass, TerrainId::DarkGrass, TerrainId::Dirt],
                ),
            ),
            (
                TerrainId::Lichen,
                definition(
                    terrain_asset_path(TerrainId::Lichen),
                    0.4,
                    &[TerrainId::MossyGrass, TerrainId::Bog, TerrainId::DarkGrass],
                ),
            ),
            (
                TerrainId::MixedGround,
                definition(
                    terrain_asset_path(TerrainId::MixedGround),
                    0.4,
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
        if asset_path_available_on_host(&requested_path) {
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
            } else if !asset_path_available_on_host(&asset_root.join(path)) {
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
            if !asset_path_available_on_host(&fallback_path) {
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
        repetition_scale: 6.0,
        brightness: 1.0,
        transition_width,
        compatible_secondary_terrains: compatible_secondary_terrains.into(),
    }
}

fn missing_fallback_suffix(path: &Path) -> String {
    if asset_path_available_on_host(path) {
        String::new()
    } else {
        format!(
            " The fallback texture is also missing at '{}'; restore it before terrain rendering.",
            path.display()
        )
    }
}

fn asset_path_available_on_host(path: &Path) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        let _ = path;
        true
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        path.is_file()
    }
}

pub struct TerrainTextureRegistryPlugin;

impl Plugin for TerrainTextureRegistryPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TerrainTextureRegistry>()
            .init_resource::<TerrainTextureAssets>()
            .init_resource::<TerrainTextureArray>()
            .add_systems(Startup, report_registry_diagnostics)
            .add_systems(Update, prepare_terrain_texture_array);
    }
}

fn terrain_texture_handles(
    asset_server: &AssetServer,
    registry: &TerrainTextureRegistry,
) -> TerrainTextureAssets {
    let mut textures = TerrainTextureAssets {
        requested: true,
        ..default()
    };
    for terrain in TerrainId::ALL {
        let resolution = registry.resolve(terrain.as_str(), Path::new("assets"));
        textures.handles.insert(
            terrain,
            load_terrain_image(asset_server, resolution.definition.asset_path.clone()),
        );
    }
    textures
}

fn load_terrain_image(asset_server: &AssetServer, path: String) -> Handle<Image> {
    asset_server
        .load_builder()
        .with_settings(configure_terrain_image_settings)
        .load(path)
}

fn configure_terrain_image_settings(settings: &mut ImageLoaderSettings) {
    let mut sampler = ImageSamplerDescriptor::linear();
    sampler.set_address_mode(ImageAddressMode::Repeat);
    settings.sampler = ImageSampler::Descriptor(sampler);
    settings.is_srgb = true;
}

fn report_registry_diagnostics(registry: Res<TerrainTextureRegistry>) {
    for diagnostic in registry.validate(Path::new("assets")) {
        warn!("Terrain texture registry: {diagnostic}");
    }
}

#[cfg(test)]
mod tests {
    use std::{collections::HashSet, fs, path::PathBuf};

    use bevy::image::ImageFilterMode;
    use bevy::render::render_resource::TextureFormat;

    use super::*;

    fn assets_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("assets")
    }

    fn test_texture(width: u32, color: [u8; 4]) -> Image {
        let mut sampler = ImageSamplerDescriptor::linear();
        sampler.set_address_mode(ImageAddressMode::Repeat);
        let data = color
            .into_iter()
            .cycle()
            .take((width * 2 * 4) as usize)
            .collect();
        let mut image = Image::new(
            Extent3d {
                width,
                height: 2,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            data,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
        );
        image.sampler = ImageSampler::Descriptor(sampler);
        image
    }

    #[test]
    fn combined_terrain_array_keeps_srgb_pixels_and_repeat_sampler_per_layer() {
        let grass = test_texture(2, [38, 104, 51, 255]);
        let dirt = test_texture(2, [126, 78, 42, 255]);
        let expected = [
            grass.data.as_deref().unwrap(),
            dirt.data.as_deref().unwrap(),
        ]
        .concat();

        let array = combine_terrain_texture_images(&[&grass, &dirt]).unwrap();

        assert_eq!(array.width(), 2);
        assert_eq!(array.height(), 2);
        assert_eq!(array.texture_descriptor.size.depth_or_array_layers, 2);
        assert_eq!(
            array.texture_descriptor.format,
            TextureFormat::Rgba8UnormSrgb
        );
        assert_eq!(array.data.as_deref(), Some(expected.as_slice()));
        assert_eq!(
            array.texture_view_descriptor.unwrap().dimension,
            Some(TextureViewDimension::D2Array)
        );
        let ImageSampler::Descriptor(sampler) = array.sampler else {
            panic!("terrain array must keep the source sampler");
        };
        assert_eq!(sampler.address_mode_u, ImageAddressMode::Repeat);
        assert_eq!(sampler.address_mode_v, ImageAddressMode::Repeat);
    }

    #[test]
    fn combined_terrain_array_rejects_mismatched_source_dimensions() {
        let grass = test_texture(2, [38, 104, 51, 255]);
        let dirt = test_texture(4, [126, 78, 42, 255]);

        assert!(
            combine_terrain_texture_images(&[&grass, &dirt])
                .unwrap_err()
                .contains("different size or format")
        );
    }

    fn image_app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(AssetPlugin::default())
            .add_plugins(ImagePlugin::default_nearest())
            .add_plugins(TerrainTextureRegistryPlugin);
        app.finish();
        app.cleanup();
        app
    }

    #[test]
    fn default_registry_maps_all_stable_ids_to_the_supplied_textures() {
        let registry = TerrainTextureRegistry::default();
        let rows = TERRAIN_ASSET_MANIFEST.lines().skip(1).collect::<Vec<_>>();
        assert_eq!(rows.len(), TerrainId::ALL.len());

        let mut seen = Vec::new();
        for row in rows {
            let (identifier, path) = row.split_once('\t').unwrap();
            let terrain = TerrainId::parse(identifier).unwrap();
            assert!(
                !seen.contains(&terrain),
                "duplicate terrain ID: {identifier}"
            );
            seen.push(terrain);
            assert_eq!(registry.entry(terrain).unwrap().asset_path, path);
        }

        assert_eq!(registry.entries.len(), TerrainId::ALL.len());
        for terrain in TerrainId::ALL {
            assert!(seen.contains(&terrain));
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
    fn shoreline_uses_wetland_sources_compatible_terrains_and_tunable_widths() {
        let mut registry = TerrainTextureRegistry::default();
        let water = registry.entry(TerrainId::Water).unwrap();
        let mud = registry.entry(TerrainId::Mud).unwrap();
        let bog = registry.entry(TerrainId::Bog).unwrap();

        assert!(water.asset_path.ends_with("clear-shallow-water-001.png"));
        assert!(mud.asset_path.ends_with("bog-mud-001.png"));
        assert!(bog.asset_path.ends_with("mossy-bog-mat-001.png"));
        assert!(
            water
                .compatible_secondary_terrains
                .contains(&TerrainId::Mud)
        );
        assert!(
            water
                .compatible_secondary_terrains
                .contains(&TerrainId::Bog)
        );
        assert!(
            mud.compatible_secondary_terrains
                .contains(&TerrainId::Water)
        );
        assert!(
            bog.compatible_secondary_terrains
                .contains(&TerrainId::Water)
        );
        assert!(
            bog.compatible_secondary_terrains
                .contains(&TerrainId::MossyGrass)
        );
        assert_eq!(water.transition_width, 0.45);
        assert_eq!(mud.transition_width, 0.6);
        assert_eq!(bog.transition_width, 0.55);

        let mut configured_mud = mud.clone();
        configured_mud.transition_width = 0.7;
        registry.register(TerrainId::Mud, configured_mud);
        assert_eq!(
            registry.entry(TerrainId::Mud).unwrap().transition_width,
            0.7
        );
    }

    #[test]
    fn unknown_identifier_has_actionable_diagnostic_and_uses_grass_fallback() {
        let registry = TerrainTextureRegistry::default();
        let resolution = registry.resolve("lava", &assets_root());

        assert_eq!(resolution.terrain, TerrainId::Grass);
        assert_eq!(
            resolution.definition.asset_path,
            terrain_asset_path(TerrainId::Grass)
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
            assets_root().join(terrain_asset_path(TerrainId::Grass)),
            tile_dir.join(
                Path::new(terrain_asset_path(TerrainId::Grass))
                    .file_name()
                    .unwrap(),
            ),
        )
        .unwrap();

        let resolution = registry.resolve("water", &temp_root);
        fs::remove_dir_all(&temp_root).unwrap();

        assert_eq!(resolution.terrain, TerrainId::Grass);
        assert_eq!(
            resolution.definition.asset_path,
            terrain_asset_path(TerrainId::Grass)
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
    fn terrain_images_repeat_linearly_in_srgb_and_keep_source_row_order() {
        let mut settings = ImageLoaderSettings::default();
        configure_terrain_image_settings(&mut settings);
        let bytes = fs::read(assets_root().join("fixtures/terrain-orientation.png")).unwrap();
        let image = Image::from_buffer(
            &bytes,
            bevy::image::ImageType::Extension("png"),
            bevy::image::CompressedImageFormats::default(),
            settings.is_srgb,
            settings.sampler,
            settings.asset_usage,
        )
        .unwrap();
        assert!(image.texture_descriptor.format.is_srgb());
        assert_eq!(image.texture_descriptor.mip_level_count, 1);
        assert_eq!(
            image.data.as_deref(),
            Some(
                [
                    255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 0, 255,
                ]
                .as_slice()
            )
        );
        let ImageSampler::Descriptor(sampler) = &image.sampler else {
            panic!("terrain images must use an explicit sampler");
        };
        assert_eq!(sampler.address_mode_u, ImageAddressMode::Repeat);
        assert_eq!(sampler.address_mode_v, ImageAddressMode::Repeat);
        assert_eq!(sampler.mag_filter, ImageFilterMode::Linear);
        assert_eq!(sampler.min_filter, ImageFilterMode::Linear);
        assert_eq!(sampler.mipmap_filter, ImageFilterMode::Linear);
    }

    #[test]
    fn registered_textures_reuse_handles_and_missing_textures_use_grass() {
        let mut app = image_app();
        app.update();
        let startup_textures = app.world().resource::<TerrainTextureAssets>();
        assert!(!startup_textures.requested);
        assert!(startup_textures.handles.is_empty());
        let texture_array = app.world().resource::<TerrainTextureArray>();
        assert!(texture_array.handle().is_none());
        assert!(!texture_array.is_resolved());

        let registry = app.world().resource::<TerrainTextureRegistry>();
        assert_eq!(registry.fallback_id(), TerrainId::Grass);
        assert!(registry.validate(&assets_root()).is_empty());

        let mut textures = TerrainTextureAssets::default();
        let asset_server = app.world().resource::<AssetServer>();
        for path in [
            "assets/levels/level-001.tmx",
            "assets/levels/level-002.tmx",
            "assets/levels/level-003.tmx",
            "assets/levels/level-004.tmx",
        ] {
            let definition = LevelDefinition::load(path).expect("production level should parse");
            assert!(definition.ground_terrain.is_empty());
            textures.load_for_level(&definition, asset_server, registry);
        }
        assert!(!textures.requested);
        assert!(textures.handles.is_empty());

        let definition = LevelDefinition::load("assets/fixtures/terrain-shoreline.tmx")
            .expect("terrain fixture should parse");
        assert!(!definition.ground_terrain.is_empty());
        textures.load_for_level(&definition, asset_server, registry);
        let handles: Vec<_> = TerrainId::ALL
            .into_iter()
            .map(|terrain| textures.handle(terrain).cloned().unwrap())
            .collect();
        assert!(textures.requested);

        let unique_handles: HashSet<_> = handles.iter().map(|handle| handle.id()).collect();
        assert_eq!(unique_handles.len(), TerrainId::ALL.len());

        textures.load_for_level(&definition, asset_server, registry);
        for (terrain, original) in TerrainId::ALL.into_iter().zip(&handles) {
            assert_eq!(textures.handle(terrain).unwrap().id(), original.id());
        }

        let mut registry = TerrainTextureRegistry::default();
        let mut missing_water = registry.entry(TerrainId::Water).unwrap().clone();
        missing_water.asset_path = "tiles/missing-water.png".into();
        registry.register(TerrainId::Water, missing_water);
        let fallback_handles =
            terrain_texture_handles(app.world().resource::<AssetServer>(), &registry);
        assert_eq!(
            fallback_handles.handle(TerrainId::Water).unwrap().id(),
            fallback_handles.handle(TerrainId::Grass).unwrap().id()
        );
    }
}
