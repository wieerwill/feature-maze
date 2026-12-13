use bevy::prelude::*;

use super::{
    level::{GroundTerrain, LevelDefinition},
    terrain::{TerrainId, TerrainTextureRegistry},
};

const TERRAIN_COUNT: usize = TerrainId::ALL.len();
const MAP_EDGE_EPSILON: f32 = 0.0001;

#[derive(Clone, Debug)]
pub struct TerrainBlendField {
    size_tiles: UVec2,
    tile_size: Vec2,
    terrain_ids: Vec<Option<TerrainId>>,
    transition_widths: [f32; TERRAIN_COUNT],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TerrainBlendWeights {
    values: [f32; TERRAIN_COUNT],
}

impl TerrainBlendField {
    pub fn from_level(definition: &LevelDefinition, registry: &TerrainTextureRegistry) -> Self {
        Self::from_cells(
            definition.size_tiles,
            definition.tile_size_pixels,
            &definition.ground_terrain,
            registry,
        )
    }

    fn from_cells(
        size_tiles: UVec2,
        tile_size_pixels: UVec2,
        cells: &[GroundTerrain],
        registry: &TerrainTextureRegistry,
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

        Self {
            size_tiles,
            tile_size: tile_size_pixels.as_vec2(),
            terrain_ids,
            transition_widths,
        }
    }

    pub fn sample_world(&self, position: Vec2) -> Option<TerrainBlendWeights> {
        if !position.is_finite()
            || self.size_tiles.x == 0
            || self.size_tiles.y == 0
            || self.tile_size.min_element() <= 0.0
        {
            return None;
        }

        let world_size = self.size_tiles.as_vec2() * self.tile_size;
        let x = ((position.x + world_size.x / 2.0) / self.tile_size.x)
            .clamp(0.0, (self.size_tiles.x as f32 - MAP_EDGE_EPSILON).max(0.0));
        let y = ((world_size.y / 2.0 - position.y) / self.tile_size.y)
            .clamp(0.0, (self.size_tiles.y as f32 - MAP_EDGE_EPSILON).max(0.0));
        let tile_x = x.floor() as u32;
        let tile_y = y.floor() as u32;
        let fraction_x = x.fract();
        let fraction_y = y.fract();
        let current_row = self.weights_for_row(tile_x, tile_y, fraction_x)?;

        if let Some(top_row) = tile_y
            .checked_sub(1)
            .and_then(|row| self.weights_for_row(tile_x, row, fraction_x))
        {
            let width = self.transition_width_between(&top_row, &current_row);
            if width > 0.0 && fraction_y <= width / 2.0 {
                let amount = smoothstep((fraction_y + width / 2.0) / width);
                return Some(TerrainBlendWeights::mix(top_row, current_row, amount));
            }
        }

        if tile_y + 1 < self.size_tiles.y
            && let Some(bottom_row) = self.weights_for_row(tile_x, tile_y + 1, fraction_x)
        {
            let width = self.transition_width_between(&current_row, &bottom_row);
            if width > 0.0 && 1.0 - fraction_y <= width / 2.0 {
                let amount = smoothstep((fraction_y - (1.0 - width / 2.0)) / width);
                return Some(TerrainBlendWeights::mix(current_row, bottom_row, amount));
            }
        }

        Some(current_row)
    }

    fn weights_for_row(
        &self,
        tile_x: u32,
        tile_y: u32,
        fraction_x: f32,
    ) -> Option<TerrainBlendWeights> {
        let current = self.terrain_at(tile_x, tile_y)?;

        if let Some(left) = tile_x
            .checked_sub(1)
            .and_then(|x| self.terrain_at(x, tile_y))
        {
            let width = self.transition_width(left, current);
            if left != current && width > 0.0 && fraction_x <= width / 2.0 {
                let amount = smoothstep((fraction_x + width / 2.0) / width);
                return Some(TerrainBlendWeights::between(left, current, amount));
            }
        }

        if tile_x + 1 < self.size_tiles.x
            && let Some(right) = self.terrain_at(tile_x + 1, tile_y)
        {
            let width = self.transition_width(current, right);
            if current != right && width > 0.0 && 1.0 - fraction_x <= width / 2.0 {
                let amount = smoothstep((fraction_x - (1.0 - width / 2.0)) / width);
                return Some(TerrainBlendWeights::between(current, right, amount));
            }
        }

        Some(TerrainBlendWeights::single(current))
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

    fn between(first: TerrainId, second: TerrainId, amount: f32) -> Self {
        Self::mix(Self::single(first), Self::single(second), amount)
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

#[cfg(test)]
mod tests {
    use super::*;

    fn make_field(width: u32, height: u32, ids: &[Option<TerrainId>]) -> TerrainBlendField {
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
        )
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
        let field = make_field(
            4,
            1,
            &[
                Some(TerrainId::Grass),
                Some(TerrainId::Grass),
                Some(TerrainId::MossyGrass),
                Some(TerrainId::MossyGrass),
            ],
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
    fn four_way_intersections_remain_finite_nonnegative_and_normalized() {
        let field = make_field(
            2,
            2,
            &[
                Some(TerrainId::Grass),
                Some(TerrainId::MossyGrass),
                Some(TerrainId::DarkGrass),
                Some(TerrainId::Dirt),
            ],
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
        let field = TerrainBlendField::from_level(&definition, &registry);
        let mut reversed_cells = definition.ground_terrain.clone();
        reversed_cells.reverse();
        let reversed_field = TerrainBlendField::from_cells(
            definition.size_tiles,
            definition.tile_size_pixels,
            &reversed_cells,
            &registry,
        );

        let position = Vec2::new(-384.0, 272.0);
        let weights = field.sample_world(position).unwrap();
        let repeated = field.sample_world(position).unwrap();
        let reordered = reversed_field.sample_world(position).unwrap();

        assert_eq!(definition.ground_terrain, authored_ids);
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
}
