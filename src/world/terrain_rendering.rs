use std::collections::BTreeMap;

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

use super::{
    level::GroundTerrain,
    terrain::{TerrainId, TerrainTextureRegistry},
};

// The five required Tiled layers use the default 100-unit spacing: Ground is -400 and Decoration is -300.
pub const TERRAIN_RENDER_Z: f32 = -399.0;
pub const TERRAIN_BLEND_RENDER_Z: f32 = -398.0;

pub fn build_ground_terrain_blend_mesh(size_tiles: UVec2, tile_size_pixels: UVec2) -> Mesh {
    let world_size = size_tiles.as_vec2() * tile_size_pixels.as_vec2();
    let left = -world_size.x / 2.0;
    let top = world_size.y / 2.0;
    let right = world_size.x / 2.0;
    let bottom = -world_size.y / 2.0;
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_POSITION,
        vec![
            [left, bottom, 0.0],
            [left, top, 0.0],
            [right, top, 0.0],
            [right, bottom, 0.0],
        ],
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_UV_0,
        vec![[left, bottom], [left, top], [right, top], [right, bottom]],
    )
    .with_inserted_indices(Indices::U32([0, 1, 2, 0, 2, 3].into()))
}

pub fn build_ground_terrain_meshes(
    ground_terrain: &[GroundTerrain],
    size_tiles: UVec2,
    tile_size_pixels: UVec2,
    registry: &TerrainTextureRegistry,
) -> BTreeMap<TerrainId, Mesh> {
    let mut terrain_positions = BTreeMap::<TerrainId, Vec<UVec2>>::new();
    for cell in ground_terrain {
        terrain_positions
            .entry(cell.id)
            .or_default()
            .push(cell.tile_position);
    }

    terrain_positions
        .into_iter()
        .map(|(terrain, mut positions)| {
            positions.sort_by_key(|position| (position.y, position.x));
            positions.dedup();
            let repetition_scale = registry
                .entry(terrain)
                .expect("the terrain registry contains every stable terrain ID")
                .repetition_scale;
            (
                terrain,
                build_ground_mesh(&positions, size_tiles, tile_size_pixels, repetition_scale),
            )
        })
        .collect()
}

fn build_ground_mesh(
    tile_positions: &[UVec2],
    size_tiles: UVec2,
    tile_size_pixels: UVec2,
    repetition_scale: f32,
) -> Mesh {
    let tile_size = tile_size_pixels.as_vec2();
    let world_size = size_tiles.as_vec2() * tile_size;
    let repetition_period = tile_size * repetition_scale;
    let mut positions = Vec::with_capacity(tile_positions.len() * 4);
    let mut uvs = Vec::with_capacity(tile_positions.len() * 4);
    let mut indices = Vec::with_capacity(tile_positions.len() * 6);

    for tile in tile_positions {
        let left = -world_size.x / 2.0 + tile.x as f32 * tile_size.x;
        let top = world_size.y / 2.0 - tile.y as f32 * tile_size.y;
        let right = left + tile_size.x;
        let bottom = top - tile_size.y;
        let base = positions.len() as u32;

        positions.extend([
            [left, bottom, 0.0],
            [left, top, 0.0],
            [right, top, 0.0],
            [right, bottom, 0.0],
        ]);
        uvs.extend([
            world_uv(Vec2::new(left, bottom), repetition_period),
            world_uv(Vec2::new(left, top), repetition_period),
            world_uv(Vec2::new(right, top), repetition_period),
            world_uv(Vec2::new(right, bottom), repetition_period),
        ]);
        indices.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_indices(Indices::U32(indices))
}

fn world_uv(position: Vec2, repetition_period: Vec2) -> [f32; 2] {
    [
        position.x / repetition_period.x,
        -position.y / repetition_period.y,
    ]
}

#[cfg(test)]
mod tests {
    use bevy::mesh::VertexAttributeValues;

    use super::*;

    #[test]
    fn adjacent_terrain_cells_share_world_space_uvs_and_repeat_every_six_tiles() {
        let registry = TerrainTextureRegistry::default();
        let cells = [
            GroundTerrain {
                tile_position: UVec2::new(1, 1),
                id: TerrainId::Grass,
            },
            GroundTerrain {
                tile_position: UVec2::new(2, 1),
                id: TerrainId::Grass,
            },
        ];
        let meshes =
            build_ground_terrain_meshes(&cells, UVec2::splat(4), UVec2::splat(32), &registry);
        let mesh = meshes.get(&TerrainId::Grass).unwrap();
        let Some(VertexAttributeValues::Float32x2(uvs)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0)
        else {
            panic!("terrain mesh must have UV coordinates");
        };

        assert_eq!(meshes.len(), 1);
        assert_eq!(uvs.len(), 8);
        assert_eq!(uvs[2], uvs[5]);
        assert_eq!(uvs[3], uvs[4]);
        assert!((uvs[3][0] - uvs[0][0] - 1.0 / 6.0).abs() < 0.000001);
        assert!(uvs[1][1] < uvs[0][1]);
        for terrain in TerrainId::ALL {
            assert_eq!(registry.entry(terrain).unwrap().repetition_scale, 6.0);
        }
    }

    #[test]
    fn blend_mesh_covers_the_centered_map_in_world_space() {
        let mesh = build_ground_terrain_blend_mesh(UVec2::new(4, 2), UVec2::splat(32));
        let Some(VertexAttributeValues::Float32x3(positions)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("terrain blend mesh must have positions");
        };
        let Some(VertexAttributeValues::Float32x2(uvs)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0)
        else {
            panic!("terrain blend mesh must have UV coordinates");
        };

        assert_eq!(positions[0], [-64.0, -32.0, 0.0]);
        assert_eq!(positions[2], [64.0, 32.0, 0.0]);
        assert_eq!(uvs[0], [-64.0, -32.0]);
        assert_eq!(uvs[2], [64.0, 32.0]);
        const {
            assert!(TERRAIN_RENDER_Z < TERRAIN_BLEND_RENDER_Z);
            assert!(TERRAIN_BLEND_RENDER_Z < -300.0);
        }
    }

    #[test]
    fn each_populated_terrain_uses_one_mesh_with_centered_world_positions() {
        let registry = TerrainTextureRegistry::default();
        let cells = [
            GroundTerrain {
                tile_position: UVec2::new(0, 0),
                id: TerrainId::Grass,
            },
            GroundTerrain {
                tile_position: UVec2::new(2, 1),
                id: TerrainId::Water,
            },
        ];
        let meshes =
            build_ground_terrain_meshes(&cells, UVec2::new(4, 2), UVec2::splat(32), &registry);
        let Some(VertexAttributeValues::Float32x3(grass)) = meshes
            .get(&TerrainId::Grass)
            .unwrap()
            .attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("terrain mesh must have positions");
        };
        let Some(VertexAttributeValues::Float32x3(water)) = meshes
            .get(&TerrainId::Water)
            .unwrap()
            .attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("terrain mesh must have positions");
        };

        assert_eq!(meshes.len(), 2);
        assert_eq!(grass[0], [-64.0, 0.0, 0.0]);
        assert_eq!(grass[2], [-32.0, 32.0, 0.0]);
        assert_eq!(water[0], [0.0, -32.0, 0.0]);
        assert_eq!(water[2], [32.0, 0.0, 0.0]);
        assert!((-400.0..-300.0).contains(&TERRAIN_RENDER_Z));
    }

    #[test]
    fn terrain_brush_cells_from_the_tiled_fixture_produce_one_mesh_per_terrain() {
        let definition =
            super::super::level::LevelDefinition::load("assets/fixtures/level-schema.tmx")
                .expect("terrain test fixture should parse");
        let meshes = build_ground_terrain_meshes(
            &definition.ground_terrain,
            definition.size_tiles,
            definition.tile_size_pixels,
            &TerrainTextureRegistry::default(),
        );

        assert_eq!(definition.ground_terrain.len(), TerrainId::ALL.len());
        assert_eq!(meshes.len(), TerrainId::ALL.len());
        for terrain in TerrainId::ALL {
            let Some(VertexAttributeValues::Float32x3(positions)) = meshes
                .get(&terrain)
                .unwrap()
                .attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!("terrain mesh must have positions");
            };
            assert_eq!(positions.len(), 4);
        }
    }
}
