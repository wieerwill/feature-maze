use bevy::{
    image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
    reflect::TypePath,
    render::render_resource::{
        AsBindGroup, Extent3d, ShaderType, TextureDimension, TextureFormat, TextureViewDescriptor,
        TextureViewDimension,
    },
    shader::ShaderRef,
    sprite_render::{AlphaMode2d, Material2d, Material2dPlugin},
};

use super::{
    level::{GroundTerrain, LevelDefinition},
    terrain::{TerrainId, TerrainTextureRegistry},
};

const TERRAIN_COUNT: usize = TerrainId::ALL.len();
const MAP_EDGE_EPSILON: f32 = 0.0001;
const TERRAIN_TEXTURE_ARRAY_LAYERS: u32 = TerrainId::ALL.len() as u32;
const TERRAIN_BLEND_SHADER_PATH: &str = "shaders/terrain_blend.wesl";

#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct TerrainBlendNoiseConfig {
    pub coarse_frequency: f32,
    pub fine_frequency: f32,
    pub coarse_strength: f32,
    pub fine_strength: f32,
    pub seed: u32,
    pub auto_variation_enabled: bool,
    pub patch_size_tiles: f32,
    pub patch_coverage: f32,
    pub brightness_frequency: f32,
    pub brightness_strength: f32,
}

#[cfg(debug_assertions)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum TerrainDiagnosticView {
    #[default]
    Textured,
    SemanticIds,
    BlendWeight,
    PlainColors,
}

#[cfg(debug_assertions)]
impl TerrainDiagnosticView {
    pub(crate) const fn next(self) -> Self {
        match self {
            Self::Textured => Self::SemanticIds,
            Self::SemanticIds => Self::BlendWeight,
            Self::BlendWeight => Self::PlainColors,
            Self::PlainColors => Self::Textured,
        }
    }

    pub(crate) const fn shader_value(self) -> u32 {
        match self {
            Self::Textured => 0,
            Self::SemanticIds => 1,
            Self::BlendWeight => 2,
            Self::PlainColors => 3,
        }
    }

    pub(crate) const fn label(self) -> &'static str {
        match self {
            Self::Textured => "textured terrain",
            Self::SemanticIds => "semantic terrain IDs",
            Self::BlendWeight => "selected blend weight",
            Self::PlainColors => "flat semantic colors",
        }
    }
}

impl Default for TerrainBlendNoiseConfig {
    fn default() -> Self {
        Self {
            coarse_frequency: 0.08,
            fine_frequency: 0.5,
            coarse_strength: 0.08,
            fine_strength: 0.025,
            seed: 0x6d2b_79f5,
            auto_variation_enabled: true,
            patch_size_tiles: 6.0,
            patch_coverage: 0.18,
            brightness_frequency: 1.0 / 6.0,
            brightness_strength: 0.06,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct WoodlandTerrainProfile {
    pub name: &'static str,
    pub primary: TerrainId,
    pub secondary: TerrainId,
}

pub const WOODLAND_TERRAIN_PROFILES: [WoodlandTerrainProfile; 6] = [
    WoodlandTerrainProfile {
        name: "meadow",
        primary: TerrainId::Grass,
        secondary: TerrainId::MossyGrass,
    },
    WoodlandTerrainProfile {
        name: "forest_edge",
        primary: TerrainId::MossyGrass,
        secondary: TerrainId::Lichen,
    },
    WoodlandTerrainProfile {
        name: "forest",
        primary: TerrainId::DarkGrass,
        secondary: TerrainId::LeafLitter,
    },
    WoodlandTerrainProfile {
        name: "dense_forest",
        primary: TerrainId::LeafLitter,
        secondary: TerrainId::DarkGrass,
    },
    WoodlandTerrainProfile {
        name: "forest_path",
        primary: TerrainId::Dirt,
        secondary: TerrainId::LeafLitter,
    },
    WoodlandTerrainProfile {
        name: "wetland",
        primary: TerrainId::Bog,
        secondary: TerrainId::Lichen,
    },
];

#[derive(Clone, Debug)]
pub struct TerrainBlendField {
    size_tiles: UVec2,
    tile_size_pixels: UVec2,
    terrain_ids: Vec<Option<TerrainId>>,
    transition_widths: [f32; TERRAIN_COUNT],
    woodland_secondaries: [Option<TerrainId>; TERRAIN_COUNT],
    noise_config: TerrainBlendNoiseConfig,
    noise_seed: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TerrainBlendWeights {
    values: [f32; TERRAIN_COUNT],
}

#[derive(Clone, Debug, ShaderType)]
pub struct TerrainBlendParams {
    world_size: Vec2,
    tile_size: Vec2,
    repetition_scales: [Vec4; TERRAIN_COUNT.div_ceil(4)],
    brightness_frequency: f32,
    brightness_strength: f32,
    brightness_seed: u32,
    diagnostic_mode: u32,
    diagnostic_index: u32,
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct TerrainBlendMaterial {
    #[texture(0, dimension = "2d_array")]
    #[sampler(1)]
    terrain_textures: Handle<Image>,
    #[texture(2, dimension = "2d_array")]
    #[sampler(3)]
    terrain_weights: Handle<Image>,
    #[uniform(4)]
    params: TerrainBlendParams,
}

impl TerrainBlendMaterial {
    pub fn new(
        terrain_textures: Handle<Image>,
        terrain_weights: Handle<Image>,
        size_tiles: UVec2,
        tile_size_pixels: UVec2,
        registry: &TerrainTextureRegistry,
        noise_config: TerrainBlendNoiseConfig,
        noise_seed: u32,
    ) -> Self {
        let mut repetition_scales = [Vec4::ZERO; TERRAIN_COUNT.div_ceil(4)];
        for (index, terrain) in TerrainId::ALL.into_iter().enumerate() {
            repetition_scales[index / 4][index % 4] = registry
                .entry(terrain)
                .expect("the terrain registry contains every stable terrain ID")
                .repetition_scale;
        }

        Self {
            terrain_textures,
            terrain_weights,
            params: TerrainBlendParams {
                world_size: size_tiles.as_vec2() * tile_size_pixels.as_vec2(),
                tile_size: tile_size_pixels.as_vec2(),
                repetition_scales,
                brightness_frequency: noise_config.brightness_frequency,
                brightness_strength: noise_config.brightness_strength,
                brightness_seed: noise_seed,
                diagnostic_mode: 0,
                diagnostic_index: 0,
            },
        }
    }

    #[cfg(debug_assertions)]
    pub(crate) fn diagnostic_view(&self) -> (u32, u32) {
        (self.params.diagnostic_mode, self.params.diagnostic_index)
    }

    #[cfg(debug_assertions)]
    pub(crate) fn set_diagnostic_view(&mut self, view: TerrainDiagnosticView, index: usize) {
        self.params.diagnostic_mode = view.shader_value();
        self.params.diagnostic_index = index as u32;
    }
}

impl Material2d for TerrainBlendMaterial {
    fn fragment_shader() -> ShaderRef {
        TERRAIN_BLEND_SHADER_PATH.into()
    }

    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
}

pub struct TerrainBlendPlugin;

impl Plugin for TerrainBlendPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TerrainBlendNoiseConfig>()
            .add_plugins(Material2dPlugin::<TerrainBlendMaterial>::default());
    }
}

impl TerrainBlendField {
    pub fn from_level(
        definition: &LevelDefinition,
        registry: &TerrainTextureRegistry,
        noise_config: TerrainBlendNoiseConfig,
    ) -> Self {
        Self::from_cells(
            definition.size_tiles,
            definition.tile_size_pixels,
            &definition.ground_terrain,
            registry,
            noise_config,
            noise_config.seed ^ definition.id.get().wrapping_mul(0x9e37_79b9),
        )
    }

    pub(crate) fn noise_seed(&self) -> u32 {
        self.noise_seed
    }

    fn from_cells(
        size_tiles: UVec2,
        tile_size_pixels: UVec2,
        cells: &[GroundTerrain],
        registry: &TerrainTextureRegistry,
        noise_config: TerrainBlendNoiseConfig,
        noise_seed: u32,
    ) -> Self {
        let mut terrain_ids = vec![None; (size_tiles.x * size_tiles.y) as usize];
        for cell in cells {
            if cell.tile_position.x < size_tiles.x && cell.tile_position.y < size_tiles.y {
                let index = (cell.tile_position.y * size_tiles.x + cell.tile_position.x) as usize;
                terrain_ids[index] = Some(cell.id);
            }
        }

        let transition_widths = std::array::from_fn(|index| {
            registry
                .entry(TerrainId::ALL[index])
                .expect("the terrain registry contains every stable terrain ID")
                .transition_width
        });
        let woodland_secondaries = std::array::from_fn(|index| {
            let primary = TerrainId::ALL[index];
            let profile = WOODLAND_TERRAIN_PROFILES
                .iter()
                .find(|profile| profile.primary == primary)?;
            registry
                .entry(primary)?
                .compatible_secondary_terrains
                .contains(&profile.secondary)
                .then_some(profile.secondary)
        });

        Self {
            size_tiles,
            tile_size_pixels,
            terrain_ids,
            transition_widths,
            woodland_secondaries,
            noise_config,
            noise_seed,
        }
    }

    pub(crate) fn to_weight_image(&self) -> Result<Image, String> {
        let width = self
            .size_tiles
            .x
            .checked_mul(self.tile_size_pixels.x)
            .ok_or_else(|| "terrain weight texture width overflows".to_owned())?;
        let height = self
            .size_tiles
            .y
            .checked_mul(self.tile_size_pixels.y)
            .ok_or_else(|| "terrain weight texture height overflows".to_owned())?;
        let layer_size = (width as usize)
            .checked_mul(height as usize)
            .ok_or_else(|| "terrain weight texture size overflows".to_owned())?;
        let data_len = layer_size
            .checked_mul(TERRAIN_COUNT)
            .ok_or_else(|| "terrain weight texture layer data overflows".to_owned())?;
        let mut data = vec![0; data_len];
        let world_size = self.size_tiles.as_vec2() * self.tile_size_pixels.as_vec2();

        for y in 0..height {
            for x in 0..width {
                let position = Vec2::new(
                    x as f32 + 0.5 - world_size.x / 2.0,
                    world_size.y / 2.0 - y as f32 - 0.5,
                );
                let Some(weights) = self.sample_world(position) else {
                    continue;
                };
                let pixel_index = (y * width + x) as usize;
                for (layer, weight) in weights.values.iter().enumerate() {
                    data[layer * layer_size + pixel_index] = (weight * 255.0).round() as u8;
                }
            }
        }

        let mut image = Image::new(
            Extent3d {
                width,
                height,
                depth_or_array_layers: TERRAIN_TEXTURE_ARRAY_LAYERS,
            },
            TextureDimension::D2,
            data,
            TextureFormat::R8Unorm,
            bevy::asset::RenderAssetUsages::MAIN_WORLD
                | bevy::asset::RenderAssetUsages::RENDER_WORLD,
        );
        image.texture_view_descriptor = Some(TextureViewDescriptor {
            dimension: Some(TextureViewDimension::D2Array),
            ..default()
        });
        let mut sampler = ImageSamplerDescriptor::linear();
        sampler.set_address_mode(ImageAddressMode::ClampToEdge);
        image.sampler = ImageSampler::Descriptor(sampler);

        Ok(image)
    }

    pub fn sample_world(&self, position: Vec2) -> Option<TerrainBlendWeights> {
        let tile_size = self.tile_size_pixels.as_vec2();
        if !position.is_finite()
            || self.size_tiles.x == 0
            || self.size_tiles.y == 0
            || tile_size.min_element() <= 0.0
        {
            return None;
        }

        let world_size = self.size_tiles.as_vec2() * tile_size;
        let x = ((position.x + world_size.x / 2.0) / tile_size.x)
            .clamp(0.0, (self.size_tiles.x as f32 - MAP_EDGE_EPSILON).max(0.0));
        let y = ((world_size.y / 2.0 - position.y) / tile_size.y)
            .clamp(0.0, (self.size_tiles.y as f32 - MAP_EDGE_EPSILON).max(0.0));
        let tile_x = x.floor() as u32;
        let tile_y = y.floor() as u32;
        let fraction_x = x.fract();
        let fraction_y = y.fract();
        let sample_position = Vec2::new(
            x * tile_size.x - world_size.x / 2.0,
            world_size.y / 2.0 - y * tile_size.y,
        );
        let current_row = self.weights_for_row(tile_x, tile_y, fraction_x, sample_position)?;

        if let Some(top_row) = tile_y
            .checked_sub(1)
            .and_then(|row| self.weights_for_row(tile_x, row, fraction_x, sample_position))
        {
            let width = self.transition_width_between(&top_row, &current_row);
            if width > 0.0 && fraction_y <= width / 2.0 {
                let boundary = Vec2::new(
                    sample_position.x,
                    world_size.y / 2.0 - tile_y as f32 * tile_size.y,
                );
                return Some(self.apply_woodland_patches(
                    self.blend_at_boundary(top_row, current_row, fraction_y, width, boundary),
                    sample_position,
                ));
            }
        }

        if tile_y + 1 < self.size_tiles.y
            && let Some(bottom_row) =
                self.weights_for_row(tile_x, tile_y + 1, fraction_x, sample_position)
        {
            let width = self.transition_width_between(&current_row, &bottom_row);
            if width > 0.0 && 1.0 - fraction_y <= width / 2.0 {
                let boundary = Vec2::new(
                    sample_position.x,
                    world_size.y / 2.0 - (tile_y + 1) as f32 * tile_size.y,
                );
                return Some(self.apply_woodland_patches(
                    self.blend_at_boundary(
                        current_row,
                        bottom_row,
                        fraction_y - 1.0,
                        width,
                        boundary,
                    ),
                    sample_position,
                ));
            }
        }

        Some(self.apply_woodland_patches(current_row, sample_position))
    }

    fn weights_for_row(
        &self,
        tile_x: u32,
        tile_y: u32,
        fraction_x: f32,
        sample_position: Vec2,
    ) -> Option<TerrainBlendWeights> {
        let current = self.terrain_at(tile_x, tile_y)?;

        if let Some(left) = tile_x
            .checked_sub(1)
            .and_then(|x| self.terrain_at(x, tile_y))
        {
            let width = self.transition_width(left, current);
            if left != current && width > 0.0 && fraction_x <= width / 2.0 {
                let boundary = Vec2::new(
                    -(self.size_tiles.x as f32) * self.tile_size_pixels.x as f32 / 2.0
                        + tile_x as f32 * self.tile_size_pixels.x as f32,
                    sample_position.y,
                );
                return Some(self.blend_at_boundary(
                    TerrainBlendWeights::single(left),
                    TerrainBlendWeights::single(current),
                    fraction_x,
                    width,
                    boundary,
                ));
            }
        }

        if tile_x + 1 < self.size_tiles.x
            && let Some(right) = self.terrain_at(tile_x + 1, tile_y)
        {
            let width = self.transition_width(current, right);
            if current != right && width > 0.0 && 1.0 - fraction_x <= width / 2.0 {
                let boundary = Vec2::new(
                    -(self.size_tiles.x as f32) * self.tile_size_pixels.x as f32 / 2.0
                        + (tile_x + 1) as f32 * self.tile_size_pixels.x as f32,
                    sample_position.y,
                );
                return Some(self.blend_at_boundary(
                    TerrainBlendWeights::single(current),
                    TerrainBlendWeights::single(right),
                    fraction_x - 1.0,
                    width,
                    boundary,
                ));
            }
        }

        Some(TerrainBlendWeights::single(current))
    }

    fn blend_at_boundary(
        &self,
        first: TerrainBlendWeights,
        second: TerrainBlendWeights,
        distance_tiles: f32,
        width: f32,
        boundary: Vec2,
    ) -> TerrainBlendWeights {
        let tile_size = self.tile_size_pixels.as_vec2();
        let noise_position = boundary / tile_size;
        let noise = noise_component(
            noise_position,
            self.noise_config.coarse_frequency,
            self.noise_config.coarse_strength,
            self.noise_seed,
        ) + noise_component(
            noise_position,
            self.noise_config.fine_frequency,
            self.noise_config.fine_strength,
            self.noise_seed ^ 0xa511_e9b3,
        );
        let displacement = noise.clamp(-width * 0.2, width * 0.2)
            * (1.0 - (distance_tiles.abs() / (width / 2.0))).clamp(0.0, 1.0);
        let amount = smoothstep((distance_tiles + width / 2.0 - displacement) / width);
        TerrainBlendWeights::mix(first, second, amount)
    }

    fn apply_woodland_patches(
        &self,
        weights: TerrainBlendWeights,
        position: Vec2,
    ) -> TerrainBlendWeights {
        let config = self.noise_config;
        if !config.auto_variation_enabled
            || !config.patch_size_tiles.is_finite()
            || config.patch_size_tiles <= 0.0
            || !config.patch_coverage.is_finite()
            || config.patch_coverage <= 0.0
        {
            return weights;
        }

        let mut varied = [0.0; TERRAIN_COUNT];
        let tile_position = position / self.tile_size_pixels.as_vec2();
        for (index, primary) in TerrainId::ALL.into_iter().enumerate() {
            let weight = weights.values[index];
            if weight == 0.0 {
                continue;
            }
            let Some(secondary) = self.woodland_secondaries[index] else {
                varied[index] += weight;
                continue;
            };

            let patch_weight = self.woodland_patch_weight(primary, tile_position);
            varied[index] += weight * (1.0 - patch_weight);
            varied[terrain_index(secondary)] += weight * patch_weight;
        }
        TerrainBlendWeights { values: varied }
    }

    fn woodland_patch_weight(&self, primary: TerrainId, position: Vec2) -> f32 {
        if self.noise_config.patch_coverage >= 1.0 {
            return 1.0;
        }
        let seed = self.noise_seed ^ (terrain_index(primary) as u32).wrapping_mul(0x9e37_79b9);
        let coarse = value_noise(position / self.noise_config.patch_size_tiles, seed);
        let fine = value_noise(
            position * (2.5 / self.noise_config.patch_size_tiles),
            seed ^ 0x63d8_3595,
        );
        let pattern = coarse * 0.8 + fine * 0.2;
        let threshold = 1.0 - self.noise_config.patch_coverage * 2.0;
        smoothstep((pattern - threshold + 0.1) / 0.2)
    }

    fn terrain_at(&self, x: u32, y: u32) -> Option<TerrainId> {
        self.terrain_ids
            .get((y * self.size_tiles.x + x) as usize)
            .copied()
            .flatten()
    }

    fn transition_width(&self, first: TerrainId, second: TerrainId) -> f32 {
        self.transition_widths[terrain_index(first)]
            .max(self.transition_widths[terrain_index(second)])
    }

    fn transition_width_between(
        &self,
        first: &TerrainBlendWeights,
        second: &TerrainBlendWeights,
    ) -> f32 {
        if first == second {
            return 0.0;
        }

        let mut width: f32 = 0.0;
        for (first_index, first_weight) in first.values.iter().enumerate() {
            if *first_weight == 0.0 {
                continue;
            }
            for (second_index, second_weight) in second.values.iter().enumerate() {
                if *second_weight == 0.0 || first_index == second_index {
                    continue;
                }
                width = width.max(
                    self.transition_widths[first_index].max(self.transition_widths[second_index]),
                );
            }
        }
        width
    }
}

impl TerrainBlendWeights {
    pub fn weight(&self, terrain: TerrainId) -> f32 {
        self.values[terrain_index(terrain)]
    }

    pub fn total(&self) -> f32 {
        self.values.iter().sum()
    }

    fn single(terrain: TerrainId) -> Self {
        let mut values = [0.0; TERRAIN_COUNT];
        values[terrain_index(terrain)] = 1.0;
        Self { values }
    }

    fn mix(first: Self, second: Self, amount: f32) -> Self {
        let amount = amount.clamp(0.0, 1.0);
        let mut values = std::array::from_fn(|index| {
            first.values[index] * (1.0 - amount) + second.values[index] * amount
        });
        let total: f32 = values.iter().sum();
        if total.is_finite() && total > 0.0 {
            values.iter_mut().for_each(|weight| *weight /= total);
        }
        Self { values }
    }
}

fn terrain_index(terrain: TerrainId) -> usize {
    TerrainId::ALL
        .iter()
        .position(|candidate| *candidate == terrain)
        .expect("every TerrainId has a stable blend weight index")
}

fn smoothstep(value: f32) -> f32 {
    let value = value.clamp(0.0, 1.0);
    value * value * (3.0 - 2.0 * value)
}

fn noise_component(position: Vec2, frequency: f32, strength: f32, seed: u32) -> f32 {
    if !frequency.is_finite() || frequency <= 0.0 || !strength.is_finite() || strength <= 0.0 {
        return 0.0;
    }
    value_noise(position * frequency, seed) * strength
}

fn value_noise(position: Vec2, seed: u32) -> f32 {
    let floor = position.floor();
    let cell = floor.as_ivec2();
    let fraction = (position - floor).map(smoothstep);
    let top = mix(
        lattice_noise(cell.x, cell.y, seed),
        lattice_noise(cell.x + 1, cell.y, seed),
        fraction.x,
    );
    let bottom = mix(
        lattice_noise(cell.x, cell.y + 1, seed),
        lattice_noise(cell.x + 1, cell.y + 1, seed),
        fraction.x,
    );
    mix(top, bottom, fraction.y)
}

fn lattice_noise(x: i32, y: i32, seed: u32) -> f32 {
    let mut hash =
        seed ^ (x as u32).wrapping_mul(0x9e37_79b9) ^ (y as u32).wrapping_mul(0x85eb_ca6b);
    hash ^= hash >> 16;
    hash = hash.wrapping_mul(0x7feb_352d);
    hash ^= hash >> 15;
    hash = hash.wrapping_mul(0x846c_a68b);
    hash ^= hash >> 16;
    ((hash >> 8) as f32 / 0x00ff_ffff as f32) * 2.0 - 1.0
}

fn mix(first: f32, second: f32, amount: f32) -> f32 {
    first * (1.0 - amount) + second * amount
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terrain_diagnostic_material_defaults_to_textures_and_selects_weight_channel() {
        let registry = TerrainTextureRegistry::default();
        let mut material = TerrainBlendMaterial::new(
            Handle::default(),
            Handle::default(),
            UVec2::ONE,
            UVec2::splat(32),
            &registry,
            TerrainBlendNoiseConfig::default(),
            1,
        );

        assert_eq!(material.diagnostic_view(), (0, 0));
        material.set_diagnostic_view(TerrainDiagnosticView::BlendWeight, 7);
        assert_eq!(material.diagnostic_view(), (2, 7));
    }

    fn make_field(width: u32, height: u32, ids: &[Option<TerrainId>]) -> TerrainBlendField {
        make_field_with_noise(width, height, ids, no_variation_config())
    }

    fn make_field_with_noise(
        width: u32,
        height: u32,
        ids: &[Option<TerrainId>],
        noise_config: TerrainBlendNoiseConfig,
    ) -> TerrainBlendField {
        let registry = TerrainTextureRegistry::default();
        let cells: Vec<_> = ids
            .iter()
            .enumerate()
            .filter_map(|(index, id)| {
                id.map(|id| GroundTerrain {
                    tile_position: UVec2::new(index as u32 % width, index as u32 / width),
                    id,
                })
            })
            .collect();
        TerrainBlendField::from_cells(
            UVec2::new(width, height),
            UVec2::splat(32),
            &cells,
            &registry,
            noise_config,
            noise_config.seed,
        )
    }

    fn no_noise_config() -> TerrainBlendNoiseConfig {
        TerrainBlendNoiseConfig {
            coarse_strength: 0.0,
            fine_strength: 0.0,
            auto_variation_enabled: false,
            ..default()
        }
    }

    fn no_variation_config() -> TerrainBlendNoiseConfig {
        TerrainBlendNoiseConfig {
            auto_variation_enabled: false,
            ..default()
        }
    }

    #[test]
    fn brightness_variation_defaults_and_material_parameters_are_configurable() {
        let defaults = TerrainBlendNoiseConfig::default();
        assert_eq!(defaults.brightness_frequency, 1.0 / 6.0);
        assert_eq!(defaults.brightness_strength, 0.06);

        let config = TerrainBlendNoiseConfig {
            brightness_frequency: 0.2,
            brightness_strength: 0.12,
            ..defaults
        };
        let material = TerrainBlendMaterial::new(
            default(),
            default(),
            UVec2::splat(8),
            UVec2::splat(32),
            &TerrainTextureRegistry::default(),
            config,
            1234,
        );

        assert_eq!(material.params.brightness_frequency, 0.2);
        assert_eq!(material.params.brightness_strength, 0.12);
        assert_eq!(material.params.brightness_seed, 1234);
    }

    #[test]
    fn brightness_noise_is_deterministic_bounded_and_breaks_the_texture_repeat_period() {
        let config = TerrainBlendNoiseConfig::default();
        let seed = 0x1234_5678;
        let sample = |position_tiles: Vec2| {
            1.0 + value_noise(position_tiles * config.brightness_frequency, seed)
                * config.brightness_strength
        };
        let position = Vec2::new(-5.3, 1.7);
        let first = sample(position);

        assert_eq!(first, sample(position));
        assert!((0.94..=1.06).contains(&first));
        assert!((sample(position) - sample(position + Vec2::new(0.0001, 0.0))).abs() < 0.001);
        assert!((sample(position) - sample(position + Vec2::new(6.0, 0.0))).abs() > 0.0001);

        let disabled = TerrainBlendNoiseConfig {
            brightness_strength: 0.0,
            ..config
        };
        assert_eq!(
            1.0 + value_noise(position * disabled.brightness_frequency, seed)
                * disabled.brightness_strength,
            1.0
        );
    }

    fn terrain_junction_fixture() -> (LevelDefinition, TerrainBlendField) {
        let definition = LevelDefinition::load("assets/fixtures/terrain-junctions.tmx")
            .expect("terrain junction fixture should parse");
        let field = TerrainBlendField::from_level(
            &definition,
            &TerrainTextureRegistry::default(),
            no_variation_config(),
        );
        (definition, field)
    }

    fn terrain_shoreline_fixture() -> (LevelDefinition, TerrainBlendField) {
        let definition = LevelDefinition::load("assets/fixtures/terrain-shoreline.tmx")
            .expect("terrain shoreline fixture should parse");
        let field = TerrainBlendField::from_level(
            &definition,
            &TerrainTextureRegistry::default(),
            TerrainBlendNoiseConfig::default(),
        );
        (definition, field)
    }

    fn grid_boundary(definition: &LevelDefinition, x: u32, y: u32) -> Vec2 {
        let world_size = definition.size_tiles.as_vec2() * definition.tile_size_pixels.as_vec2();
        Vec2::new(
            -world_size.x / 2.0 + x as f32 * definition.tile_size_pixels.x as f32,
            world_size.y / 2.0 - y as f32 * definition.tile_size_pixels.y as f32,
        )
    }

    fn assert_continuous_near(field: &TerrainBlendField, position: Vec2) {
        let center = field.sample_world(position).unwrap();
        for offset in [
            Vec2::new(-0.25, 0.0),
            Vec2::new(0.25, 0.0),
            Vec2::new(0.0, -0.25),
            Vec2::new(0.0, 0.25),
            Vec2::splat(-0.25),
            Vec2::splat(0.25),
        ] {
            let nearby = field.sample_world(position + offset).unwrap();
            assert_normalized(nearby);
            for (index, (center_weight, nearby_weight)) in
                center.values.iter().zip(nearby.values).enumerate()
            {
                assert!(
                    (center_weight - nearby_weight).abs() < 0.08,
                    "blend changed too quickly near {position:?} at {offset:?}, terrain {index}: {center:?} vs {nearby:?}"
                );
            }
        }
    }

    fn assert_normalized(weights: TerrainBlendWeights) {
        assert!(
            weights
                .values
                .iter()
                .all(|weight| weight.is_finite() && *weight >= 0.0)
        );
        assert!((weights.total() - 1.0).abs() < 0.000001);
    }

    #[test]
    fn uniform_regions_keep_full_weight_and_missing_cells_have_no_sample() {
        let field = make_field(3, 3, &[Some(TerrainId::Grass); 9]);
        let weights = field.sample_world(Vec2::ZERO).unwrap();

        assert_eq!(weights.weight(TerrainId::Grass), 1.0);
        assert_eq!(weights.weight(TerrainId::Water), 0.0);
        assert_eq!(make_field(3, 3, &[None; 9]).sample_world(Vec2::ZERO), None);
    }

    #[test]
    fn adjacent_regions_blend_smoothly_with_the_configured_tile_width() {
        let field = make_field_with_noise(
            4,
            1,
            &[
                Some(TerrainId::Grass),
                Some(TerrainId::Grass),
                Some(TerrainId::MossyGrass),
                Some(TerrainId::MossyGrass),
            ],
            no_noise_config(),
        );
        let left_edge = field.sample_world(Vec2::new(-6.5, 0.0)).unwrap();
        let boundary = field.sample_world(Vec2::ZERO).unwrap();
        let right_edge = field.sample_world(Vec2::new(6.5, 0.0)).unwrap();

        assert_eq!(left_edge.weight(TerrainId::Grass), 1.0);
        assert_eq!(boundary.weight(TerrainId::Grass), 0.5);
        assert_eq!(boundary.weight(TerrainId::MossyGrass), 0.5);
        assert_eq!(right_edge.weight(TerrainId::MossyGrass), 1.0);
        assert_normalized(boundary);
    }

    #[test]
    fn transition_boundaries_are_irregular_and_repeatable_in_world_space() {
        let height = 32;
        let ids: Vec<_> = (0..height)
            .flat_map(|_| [Some(TerrainId::Grass), Some(TerrainId::Dirt)])
            .collect();
        let field = make_field(2, height, &ids);
        let sample_at = |row: u32| {
            let y = height as f32 * 16.0 - (row as f32 + 0.5) * 32.0;
            field
                .sample_world(Vec2::new(0.0, y))
                .unwrap()
                .weight(TerrainId::Grass)
        };
        let weights: Vec<_> = (0..height).map(sample_at).collect();
        let minimum = weights.iter().copied().fold(f32::INFINITY, f32::min);
        let maximum = weights.iter().copied().fold(f32::NEG_INFINITY, f32::max);

        assert!(maximum - minimum > 0.02);
        let original = sample_at(12);
        for row in [2, 20, 29] {
            sample_at(row);
        }
        assert_eq!(sample_at(12), original);

        let reloaded = make_field(2, height, &ids);
        assert_eq!(
            field.to_weight_image().unwrap().data,
            reloaded.to_weight_image().unwrap().data
        );
    }

    #[test]
    fn a_one_tile_path_keeps_a_full_weight_center() {
        let ids: Vec<_> = (0..5)
            .flat_map(|_| {
                [
                    Some(TerrainId::Dirt),
                    Some(TerrainId::Grass),
                    Some(TerrainId::Dirt),
                ]
            })
            .collect();
        let field = make_field(3, 5, &ids);

        for row in 0..5 {
            let y = 5.0 * 16.0 - (row as f32 + 0.5) * 32.0;
            let weights = field.sample_world(Vec2::new(0.0, y)).unwrap();
            assert_eq!(weights.weight(TerrainId::Grass), 1.0);
        }
    }

    #[test]
    fn a_level_seed_is_stable_and_changes_between_level_ids() {
        let definition = LevelDefinition::load("assets/fixtures/level-schema.tmx")
            .expect("terrain test fixture should parse");
        let registry = TerrainTextureRegistry::default();
        let config = TerrainBlendNoiseConfig::default();
        let field = TerrainBlendField::from_level(&definition, &registry, config);
        let reloaded = TerrainBlendField::from_level(&definition, &registry, config);
        let mut other_level = definition.clone();
        other_level.id = crate::model::LevelId::new(definition.id.get() + 1);
        let other = TerrainBlendField::from_level(&other_level, &registry, config);

        assert_eq!(
            field.to_weight_image().unwrap().data,
            reloaded.to_weight_image().unwrap().data
        );
        assert_ne!(
            field.to_weight_image().unwrap().data,
            other.to_weight_image().unwrap().data
        );
    }

    #[test]
    fn tiled_junction_fixture_has_normalized_three_and_four_terrain_crossings() {
        let (definition, field) = terrain_junction_fixture();
        assert_eq!(definition.size_tiles, UVec2::new(32, 8));
        assert_eq!(definition.ground_terrain.len(), 32 * 8);

        let four_way = field
            .sample_world(grid_boundary(&definition, 12, 2))
            .unwrap();
        for terrain in [
            TerrainId::Grass,
            TerrainId::Dirt,
            TerrainId::Mud,
            TerrainId::Water,
        ] {
            assert!(four_way.weight(terrain) > 0.05);
        }
        assert_normalized(four_way);

        let three_way = field
            .sample_world(grid_boundary(&definition, 16, 6))
            .unwrap();
        for terrain in [TerrainId::Grass, TerrainId::Dirt, TerrainId::MossyGrass] {
            assert!(three_way.weight(terrain) > 0.05);
        }
        assert_normalized(three_way);
    }

    #[test]
    fn shoreline_fixture_blends_water_mud_bog_and_vegetation_without_changing_gameplay() {
        let (definition, field) = terrain_shoreline_fixture();
        let water_center = field
            .sample_world(grid_boundary(&definition, 16, 11) + Vec2::new(16.0, -16.0))
            .unwrap();
        assert_eq!(water_center.weight(TerrainId::Water), 1.0);

        let mut terrain_ids =
            vec![None; (definition.size_tiles.x * definition.size_tiles.y) as usize];
        for cell in &definition.ground_terrain {
            terrain_ids[(cell.tile_position.y * definition.size_tiles.x + cell.tile_position.x)
                as usize] = Some(cell.id);
        }
        let terrain_at = |x: u32, y: u32| terrain_ids[(y * definition.size_tiles.x + x) as usize];
        let mut has_water_mud_blend = false;
        let mut has_water_bog_lichen_overlap = false;
        let mut checked_mud_edge_continuity = false;
        let mut checked_bog_edge_continuity = false;
        let mut shoreline_water_weights = Vec::new();

        for cell in definition
            .ground_terrain
            .iter()
            .filter(|cell| cell.id == TerrainId::Water)
        {
            let x = cell.tile_position.x;
            let y = cell.tile_position.y;
            for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                let neighbor_x = x as i32 + dx;
                let neighbor_y = y as i32 + dy;
                if neighbor_x < 0
                    || neighbor_y < 0
                    || neighbor_x >= definition.size_tiles.x as i32
                    || neighbor_y >= definition.size_tiles.y as i32
                {
                    continue;
                }
                let neighbor = terrain_at(neighbor_x as u32, neighbor_y as u32);
                if !matches!(neighbor, Some(TerrainId::Mud | TerrainId::Bog)) {
                    continue;
                }
                let boundary = match (dx, dy) {
                    (-1, 0) => grid_boundary(&definition, x, y) + Vec2::new(0.0, -16.0),
                    (1, 0) => grid_boundary(&definition, x + 1, y) + Vec2::new(0.0, -16.0),
                    (0, -1) => grid_boundary(&definition, x, y) + Vec2::new(16.0, 0.0),
                    (0, 1) => grid_boundary(&definition, x, y + 1) + Vec2::new(16.0, 0.0),
                    _ => unreachable!(),
                };
                let weights = field.sample_world(boundary).unwrap();
                assert_normalized(weights);
                if neighbor == Some(TerrainId::Mud) {
                    if !checked_mud_edge_continuity {
                        assert_continuous_near(&field, boundary);
                        checked_mud_edge_continuity = true;
                    }
                    has_water_mud_blend |= weights.weight(TerrainId::Water) > 0.05
                        && weights.weight(TerrainId::Mud) > 0.05;
                }
                if neighbor == Some(TerrainId::Bog) {
                    if !checked_bog_edge_continuity {
                        assert_continuous_near(&field, boundary);
                        checked_bog_edge_continuity = true;
                    }
                    has_water_bog_lichen_overlap |= weights.weight(TerrainId::Water) > 0.05
                        && weights.weight(TerrainId::Lichen) > 0.02;
                }
                shoreline_water_weights.push(weights.weight(TerrainId::Water));
            }
        }

        let min_water = shoreline_water_weights
            .iter()
            .copied()
            .fold(f32::INFINITY, f32::min);
        let max_water = shoreline_water_weights
            .iter()
            .copied()
            .fold(f32::NEG_INFINITY, f32::max);
        assert!(max_water - min_water > 0.02);
        assert!(has_water_mud_blend);
        assert!(has_water_bog_lichen_overlap);

        let gameplay_geometry = definition.collision_geometry();
        assert_eq!(gameplay_geometry.solids.len(), 1);
        assert_eq!(gameplay_geometry.traversals.len(), 1);
        assert_eq!(
            gameplay_geometry.traversals[0].allowed_character,
            crate::model::CharacterKind::Witch
        );
        assert_eq!(definition.collision_geometry(), gameplay_geometry);
    }

    #[test]
    fn shoreline_transition_widths_follow_registry_configuration() {
        let (definition, _) = terrain_shoreline_fixture();
        let mut registry = TerrainTextureRegistry::default();
        let field = TerrainBlendField::from_level(
            &definition,
            &registry,
            TerrainBlendNoiseConfig::default(),
        );
        assert_eq!(
            field.transition_width(TerrainId::Water, TerrainId::Mud),
            0.6
        );
        assert_eq!(
            field.transition_width(TerrainId::Water, TerrainId::Bog),
            0.55
        );

        let mut mud = registry.entry(TerrainId::Mud).unwrap().clone();
        mud.transition_width = 0.7;
        registry.register(TerrainId::Mud, mud);
        let customized = TerrainBlendField::from_level(
            &definition,
            &registry,
            TerrainBlendNoiseConfig::default(),
        );
        assert_eq!(
            customized.transition_width(TerrainId::Water, TerrainId::Mud),
            0.7
        );
    }

    #[test]
    fn diagonal_convex_and_concave_boundaries_are_continuous() {
        let (definition, field) = terrain_junction_fixture();
        let diagonal = field
            .sample_world(grid_boundary(&definition, 4, 4))
            .unwrap();
        assert!(diagonal.weight(TerrainId::Grass) > 0.05);
        assert!(diagonal.weight(TerrainId::Dirt) > 0.05);
        assert_normalized(diagonal);
        assert_continuous_near(&field, grid_boundary(&definition, 4, 4));
        assert_continuous_near(&field, grid_boundary(&definition, 25, 1));
        assert_continuous_near(&field, grid_boundary(&definition, 27, 2));
    }

    #[test]
    fn isolated_patch_remains_visible_and_map_edges_clamp_safely() {
        let (definition, field) = terrain_junction_fixture();
        let patch_center = grid_boundary(&definition, 21, 3) + Vec2::new(16.0, -16.0);
        let patch = field.sample_world(patch_center).unwrap();
        assert_eq!(patch.weight(TerrainId::MossyGrass), 1.0);

        let world_size = definition.size_tiles.as_vec2() * definition.tile_size_pixels.as_vec2();
        let map_corner = world_size / 2.0;
        let edge_sample = field.sample_world(map_corner).unwrap();
        let outside_sample = field
            .sample_world(map_corner + Vec2::splat(1024.0))
            .unwrap();
        assert_eq!(edge_sample, outside_sample);
        assert_normalized(edge_sample);
    }

    #[test]
    fn blend_is_continuous_across_a_virtual_sixteen_tile_chunk_boundary() {
        let (definition, field) = terrain_junction_fixture();
        let boundary = grid_boundary(&definition, 16, 4);
        assert_continuous_near(&field, boundary);
    }

    #[test]
    fn value_noise_is_continuous_across_negative_lattice_boundaries() {
        for boundary in [-12.0, 0.0, 12.0] {
            let before = value_noise(Vec2::new(boundary - 0.0001, -4.0), 1234);
            let after = value_noise(Vec2::new(boundary + 0.0001, -4.0), 1234);
            assert!((before - after).abs() < 0.01);
        }
    }

    #[test]
    fn woodland_profiles_use_only_registered_compatible_secondaries() {
        let registry = TerrainTextureRegistry::default();
        assert_eq!(
            WOODLAND_TERRAIN_PROFILES.map(|profile| profile.name),
            [
                "meadow",
                "forest_edge",
                "forest",
                "dense_forest",
                "forest_path",
                "wetland"
            ]
        );
        for profile in WOODLAND_TERRAIN_PROFILES {
            assert!(
                registry
                    .entry(profile.primary)
                    .unwrap()
                    .compatible_secondary_terrains
                    .contains(&profile.secondary)
            );
        }
    }

    #[test]
    fn large_woodland_regions_get_coherent_moss_and_leaf_litter_patches() {
        let size = 24;
        let config = TerrainBlendNoiseConfig::default();
        let make_samples = |terrain| {
            let ids = vec![Some(terrain); (size * size) as usize];
            let field = make_field_with_noise(size, size, &ids, config);
            let field = &field;
            (0..size)
                .flat_map(|y| {
                    (0..size).map(move |x| {
                        let position = Vec2::new(
                            (x as f32 + 0.5 - size as f32 / 2.0) * 32.0,
                            (size as f32 / 2.0 - y as f32 - 0.5) * 32.0,
                        );
                        field.sample_world(position).unwrap()
                    })
                })
                .collect::<Vec<_>>()
        };
        let grass = make_samples(TerrainId::Grass);
        let forest = make_samples(TerrainId::DarkGrass);
        let moss_patches = grass
            .iter()
            .filter(|weights| weights.weight(TerrainId::MossyGrass) > 0.5)
            .count();
        let leaf_patches = forest
            .iter()
            .filter(|weights| weights.weight(TerrainId::LeafLitter) > 0.5)
            .count();

        assert!(moss_patches > 0 && moss_patches < grass.len());
        assert!(leaf_patches > 0 && leaf_patches < forest.len());
        for weights in &grass {
            for terrain in TerrainId::ALL {
                if ![TerrainId::Grass, TerrainId::MossyGrass].contains(&terrain) {
                    assert_eq!(weights.weight(terrain), 0.0);
                }
            }
            assert_normalized(*weights);
        }

        let mask: Vec<_> = forest
            .iter()
            .map(|weights| weights.weight(TerrainId::LeafLitter) > 0.5)
            .collect();
        let mut changes = 0;
        for y in 0..size {
            for x in 0..size {
                let index = (y * size + x) as usize;
                changes += usize::from(x + 1 < size && mask[index] != mask[index + 1]);
                changes += usize::from(y + 1 < size && mask[index] != mask[index + size as usize]);
            }
        }
        assert!(changes < (size * (size - 1) * 2 / 2) as usize);
    }

    #[test]
    fn patch_size_coverage_and_disable_switch_control_only_visual_variation() {
        let size = 24;
        let ids = vec![Some(TerrainId::Grass); (size * size) as usize];
        let enabled = TerrainBlendNoiseConfig {
            patch_coverage: 0.3,
            ..default()
        };
        let disabled = TerrainBlendNoiseConfig {
            auto_variation_enabled: false,
            ..enabled
        };
        let no_coverage = TerrainBlendNoiseConfig {
            patch_coverage: 0.0,
            ..enabled
        };
        let smaller_patches = TerrainBlendNoiseConfig {
            patch_size_tiles: 2.0,
            ..enabled
        };
        let full_coverage = TerrainBlendNoiseConfig {
            patch_coverage: 1.0,
            ..enabled
        };
        let sample_grid = |config| {
            let field = make_field_with_noise(size, size, &ids, config);
            let field = &field;
            (0..size)
                .flat_map(|y| {
                    (0..size).map(move |x| {
                        let position = Vec2::new(
                            (x as f32 + 0.5 - size as f32 / 2.0) * 32.0,
                            (size as f32 / 2.0 - y as f32 - 0.5) * 32.0,
                        );
                        field.sample_world(position).unwrap()
                    })
                })
                .collect::<Vec<_>>()
        };
        let enabled_samples = sample_grid(enabled);
        let disabled_samples = sample_grid(disabled);
        let zero_coverage_samples = sample_grid(no_coverage);
        let smaller_patch_samples = sample_grid(smaller_patches);
        assert!(
            enabled_samples
                .iter()
                .zip(&disabled_samples)
                .any(|(enabled, disabled)| enabled != disabled)
        );
        assert!(
            disabled_samples
                .iter()
                .zip(&zero_coverage_samples)
                .all(|(disabled, zero_coverage)| disabled == zero_coverage)
        );
        assert!(
            enabled_samples
                .iter()
                .zip(&smaller_patch_samples)
                .any(|(enabled, smaller)| enabled != smaller)
        );

        let full = make_field_with_noise(size, size, &ids, full_coverage)
            .sample_world(Vec2::ZERO)
            .unwrap();
        assert_eq!(full.weight(TerrainId::Grass), 0.0);
        assert_eq!(full.weight(TerrainId::MossyGrass), 1.0);
    }

    #[test]
    fn automatic_patches_leave_authored_placement_and_gameplay_geometry_unchanged() {
        let definition = LevelDefinition::load("assets/levels/level-001.tmx")
            .expect("production level should parse");
        let authored_terrain = definition.ground_terrain.clone();
        let collision_geometry = definition.collision_geometry();
        let field = TerrainBlendField::from_level(
            &definition,
            &TerrainTextureRegistry::default(),
            TerrainBlendNoiseConfig::default(),
        );
        field.to_weight_image().unwrap();

        assert_eq!(definition.ground_terrain, authored_terrain);
        assert_eq!(definition.collision_geometry(), collision_geometry);
    }

    #[test]
    fn junction_weight_texture_has_no_uninitialized_pixels() {
        let (_, field) = terrain_junction_fixture();
        let image = field.to_weight_image().unwrap();
        let width = image.width() as usize;
        let layer_size = width * image.height() as usize;
        let data = image.data.unwrap();

        for pixel in 0..layer_size {
            let total: u16 = (0..TERRAIN_COUNT)
                .map(|layer| u16::from(data[layer * layer_size + pixel]))
                .sum();
            assert!((254..=256).contains(&total));
        }
    }

    #[test]
    fn four_way_intersections_remain_finite_nonnegative_and_normalized() {
        let field = make_field_with_noise(
            2,
            2,
            &[
                Some(TerrainId::Grass),
                Some(TerrainId::MossyGrass),
                Some(TerrainId::DarkGrass),
                Some(TerrainId::Dirt),
            ],
            no_noise_config(),
        );
        let weights = field.sample_world(Vec2::ZERO).unwrap();

        for terrain in [
            TerrainId::Grass,
            TerrainId::MossyGrass,
            TerrainId::DarkGrass,
            TerrainId::Dirt,
        ] {
            assert!((weights.weight(terrain) - 0.25).abs() < 0.000001);
        }
        assert_normalized(weights);
    }

    #[test]
    fn tiled_fixture_blends_across_a_virtual_chunk_edge_without_changing_authored_ids() {
        let definition = LevelDefinition::load("assets/fixtures/level-schema.tmx")
            .expect("terrain test fixture should parse");
        let authored_ids = definition.ground_terrain.clone();
        let registry = TerrainTextureRegistry::default();
        let noise_config = no_noise_config();
        let collision_geometry = definition.collision_geometry();
        let field = TerrainBlendField::from_level(&definition, &registry, noise_config);
        let mut reversed_cells = definition.ground_terrain.clone();
        reversed_cells.reverse();
        let reversed_field = TerrainBlendField::from_cells(
            definition.size_tiles,
            definition.tile_size_pixels,
            &reversed_cells,
            &registry,
            noise_config,
            noise_config.seed ^ definition.id.get().wrapping_mul(0x9e37_79b9),
        );

        let position = Vec2::new(-384.0, 272.0);
        let weights = field.sample_world(position).unwrap();
        let repeated = field.sample_world(position).unwrap();
        let reordered = reversed_field.sample_world(position).unwrap();

        assert_eq!(definition.ground_terrain, authored_ids);
        assert_eq!(definition.collision_geometry(), collision_geometry);
        assert_eq!(weights, repeated);
        assert_eq!(weights, reordered);
        assert_eq!(weights.weight(TerrainId::Mud), 0.5);
        assert_eq!(weights.weight(TerrainId::Water), 0.5);
        assert_normalized(weights);
    }

    #[test]
    fn every_sample_in_a_mixed_grid_is_normalized() {
        let field = make_field(
            3,
            3,
            &[
                Some(TerrainId::Grass),
                Some(TerrainId::MossyGrass),
                Some(TerrainId::DarkGrass),
                Some(TerrainId::Dirt),
                Some(TerrainId::Bog),
                Some(TerrainId::Water),
                Some(TerrainId::LeafLitter),
                Some(TerrainId::Lichen),
                Some(TerrainId::MixedGround),
            ],
        );

        for y in (-48..=48).step_by(4) {
            for x in (-48..=48).step_by(4) {
                assert_normalized(field.sample_world(Vec2::new(x as f32, y as f32)).unwrap());
            }
        }
    }

    #[test]
    fn weight_texture_blends_grass_to_dirt_and_moss_without_empty_pixels() {
        for secondary in [TerrainId::Dirt, TerrainId::MossyGrass] {
            let field = make_field(2, 1, &[Some(TerrainId::Grass), Some(secondary)]);
            let image = field.to_weight_image().unwrap();
            let width = image.width() as usize;
            let height = image.height() as usize;
            let layer_size = width * height;
            let data = image.data.as_ref().unwrap();

            assert_eq!(image.width(), 64);
            assert_eq!(image.height(), 32);
            assert_eq!(
                image.texture_descriptor.size.depth_or_array_layers,
                TERRAIN_COUNT as u32
            );
            for y in 0..height {
                for x in 0..width {
                    let pixel = y * width + x;
                    let total: u16 = (0..TERRAIN_COUNT)
                        .map(|layer| u16::from(data[layer * layer_size + pixel]))
                        .sum();
                    assert!((254..=256).contains(&total));
                }
            }

            let boundary_pixel = 31;
            let grass_weight = data[terrain_index(TerrainId::Grass) * layer_size
                + height / 2 * width
                + boundary_pixel];
            let secondary_weight =
                data[terrain_index(secondary) * layer_size + height / 2 * width + boundary_pixel];
            assert!(grass_weight > 0);
            assert!(secondary_weight > 0);
        }
    }

    #[test]
    fn missing_ground_cells_encode_zero_weights_for_the_fallback_mesh() {
        let field = make_field(2, 1, &[None, None]);

        assert!(
            field
                .to_weight_image()
                .unwrap()
                .data
                .unwrap()
                .iter()
                .all(|weight| *weight == 0)
        );
    }

    #[cfg(target_os = "macos")]
    #[test]
    #[ignore = "requires native Metal rendering"]
    fn offscreen_metal_terrain_modes_render_and_report_frame_times() {
        use std::{thread, time::Instant};

        use bevy::{
            camera::RenderTarget,
            image::Image,
            render::{
                RenderPlugin,
                render_resource::{PollType, TextureFormat},
                renderer::RenderDevice,
                view::window::screenshot::{Screenshot, save_to_disk},
            },
            window::ExitCondition,
            winit::WinitPlugin,
        };

        use crate::world::{
            terrain::{TerrainTextureAssets, combine_terrain_texture_images},
            terrain_rendering::{
                TERRAIN_BLEND_RENDER_Z, TERRAIN_RENDER_Z, build_ground_terrain_blend_mesh,
                build_ground_terrain_meshes,
            },
        };

        const WIDTH: u32 = 1280;
        const HEIGHT: u32 = 720;
        const WARMUP_FRAMES: usize = 30;
        const MEASURED_FRAMES: usize = 120;
        const SAMPLES: usize = 5;

        let screenshot_dir = std::env::var_os("FEATURE_LABYRINTH_TERRAIN_SCREENSHOT_DIR")
            .map(std::path::PathBuf::from);
        if let Some(directory) = &screenshot_dir {
            std::fs::create_dir_all(directory).expect("screenshot directory should be writable");
        }

        let definition = LevelDefinition::load("assets/fixtures/terrain-shoreline.tmx")
            .expect("terrain performance fixture should parse");
        let registry = TerrainTextureRegistry::default();
        let mut app = App::new();
        app.add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: None,
                    exit_condition: ExitCondition::DontExit,
                    ..default()
                })
                .set(ImagePlugin::default_nearest())
                .set(RenderPlugin {
                    synchronous_pipeline_compilation: true,
                    ..default()
                })
                .disable::<WinitPlugin>(),
        )
        .add_plugins(TerrainBlendPlugin)
        .insert_resource(registry.clone());

        let mut textures = TerrainTextureAssets::default();
        textures.load_for_level(
            &definition,
            app.world().resource::<AssetServer>(),
            &registry,
        );
        app.world_mut().insert_resource(textures);
        app.finish();
        app.cleanup();
        let mut sub_apps = std::mem::take(app.sub_apps_mut());
        let source_handles: Vec<_> = TerrainId::ALL
            .into_iter()
            .map(|terrain| {
                sub_apps
                    .main
                    .world()
                    .resource::<TerrainTextureAssets>()
                    .handle(terrain)
                    .cloned()
                    .expect("each terrain should have a source image handle")
            })
            .collect();

        let mut sources_loaded = false;
        for _ in 0..1000 {
            sub_apps.update();
            sub_apps
                .main
                .world()
                .resource::<RenderDevice>()
                .wgpu_device()
                .poll(PollType::Wait {
                    submission_index: None,
                    timeout: None,
                })
                .expect("Metal rendering should finish the frame");
            sources_loaded = source_handles.iter().all(|handle| {
                sub_apps
                    .main
                    .world()
                    .resource::<Assets<Image>>()
                    .get(handle)
                    .is_some()
            });
            if sources_loaded {
                break;
            }
            thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(sources_loaded, "terrain source images should load on Metal");

        let source_images: Vec<_> = source_handles
            .iter()
            .map(|handle| {
                sub_apps
                    .main
                    .world()
                    .resource::<Assets<Image>>()
                    .get(handle)
                    .unwrap()
                    .clone()
            })
            .collect();
        let fallback_textures: std::collections::BTreeMap<_, _> =
            TerrainId::ALL.into_iter().zip(source_handles).collect();
        let source_refs: Vec<_> = source_images.iter().collect();
        let texture_array = combine_terrain_texture_images(&source_refs)
            .expect("terrain images should form the shader texture array");
        let field = TerrainBlendField::from_level(
            &definition,
            &registry,
            TerrainBlendNoiseConfig::default(),
        );
        let terrain_array_handle = sub_apps
            .main
            .world_mut()
            .resource_mut::<Assets<Image>>()
            .add(texture_array);
        let weights_handle = sub_apps
            .main
            .world_mut()
            .resource_mut::<Assets<Image>>()
            .add(field.to_weight_image().unwrap());
        let material = sub_apps
            .main
            .world_mut()
            .resource_mut::<Assets<TerrainBlendMaterial>>()
            .add(TerrainBlendMaterial::new(
                terrain_array_handle,
                weights_handle,
                definition.size_tiles,
                definition.tile_size_pixels,
                &registry,
                TerrainBlendNoiseConfig::default(),
                field.noise_seed(),
            ));
        let target = sub_apps
            .main
            .world_mut()
            .resource_mut::<Assets<Image>>()
            .add(Image::new_target_texture(
                WIDTH,
                HEIGHT,
                TextureFormat::Rgba8UnormSrgb,
                None,
            ));

        {
            let world = sub_apps.main.world_mut();
            let meshes = build_ground_terrain_meshes(
                &definition.ground_terrain,
                definition.size_tiles,
                definition.tile_size_pixels,
                &registry,
            );
            for (terrain, mesh) in meshes {
                let mesh = world.resource_mut::<Assets<Mesh>>().add(mesh);
                let material = world
                    .resource_mut::<Assets<ColorMaterial>>()
                    .add(ColorMaterial {
                        texture: fallback_textures.get(&terrain).cloned(),
                        ..default()
                    });
                world.spawn((
                    Mesh2d(mesh),
                    MeshMaterial2d(material),
                    Transform::from_xyz(0.0, 0.0, TERRAIN_RENDER_Z),
                ));
            }

            let overlay_mesh =
                world
                    .resource_mut::<Assets<Mesh>>()
                    .add(build_ground_terrain_blend_mesh(
                        definition.size_tiles,
                        definition.tile_size_pixels,
                    ));
            world.spawn((
                Mesh2d(overlay_mesh),
                MeshMaterial2d(material.clone()),
                Transform::from_xyz(0.0, 0.0, TERRAIN_BLEND_RENDER_Z),
            ));
            world.spawn((
                Camera2d,
                RenderTarget::Image(target.clone().into()),
                Transform::default(),
            ));
        }

        let mut samples = std::collections::BTreeMap::from([
            ("plain", Vec::with_capacity(SAMPLES)),
            ("textured", Vec::with_capacity(SAMPLES)),
        ]);
        for sample in 0..SAMPLES {
            let views = if sample % 2 == 0 {
                [
                    (TerrainDiagnosticView::PlainColors, "plain"),
                    (TerrainDiagnosticView::Textured, "textured"),
                ]
            } else {
                [
                    (TerrainDiagnosticView::Textured, "textured"),
                    (TerrainDiagnosticView::PlainColors, "plain"),
                ]
            };
            for (view, label) in views {
                sub_apps
                    .main
                    .world_mut()
                    .resource_mut::<Assets<TerrainBlendMaterial>>()
                    .get_mut(&material)
                    .unwrap()
                    .set_diagnostic_view(view, 0);
                for _ in 0..WARMUP_FRAMES {
                    sub_apps.update();
                    sub_apps
                        .main
                        .world()
                        .resource::<RenderDevice>()
                        .wgpu_device()
                        .poll(PollType::Wait {
                            submission_index: None,
                            timeout: None,
                        })
                        .unwrap();
                }

                if sample == 0
                    && let Some(directory) = &screenshot_dir
                {
                    let path = directory.join(format!("terrain-shoreline-{label}.png"));
                    sub_apps
                        .main
                        .world_mut()
                        .spawn(Screenshot::image(target.clone()))
                        .observe(save_to_disk(path));
                }

                let started = Instant::now();
                for _ in 0..MEASURED_FRAMES {
                    sub_apps.update();
                    sub_apps
                        .main
                        .world()
                        .resource::<RenderDevice>()
                        .wgpu_device()
                        .poll(PollType::Wait {
                            submission_index: None,
                            timeout: None,
                        })
                        .unwrap();
                }
                samples
                    .get_mut(label)
                    .unwrap()
                    .push(started.elapsed().as_secs_f64() * 1000.0 / MEASURED_FRAMES as f64);
            }
        }

        if let Some(directory) = screenshot_dir {
            for label in ["plain", "textured"] {
                assert!(
                    directory
                        .join(format!("terrain-shoreline-{label}.png"))
                        .is_file(),
                    "the {label} terrain screenshot should be written"
                );
            }
        }

        for label in ["plain", "textured"] {
            let mut values = samples.remove(label).unwrap();
            values.sort_by(f64::total_cmp);
            let median_ms = values[values.len() / 2];
            println!(
                "terrain benchmark adapter=Metal fixture=terrain-shoreline mode={label} resolution={WIDTH}x{HEIGHT} terrain_meshes=6 median_ms={median_ms:.3} fps={:.1} samples_ms={values:?}",
                1000.0 / median_ms
            );
        }
    }
}
