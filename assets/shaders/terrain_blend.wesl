struct TerrainBlendVertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(2) uv: vec2<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var terrain_textures: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var terrain_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var terrain_weights: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var weight_sampler: sampler;

struct TerrainBlendParams {
    world_size: vec2<f32>,
    tile_size: vec2<f32>,
    repetition_scales: array<vec4<f32>, 3>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(4) var<uniform> params: TerrainBlendParams;

@fragment
fn fragment(input: TerrainBlendVertexOutput) -> @location(0) vec4<f32> {
    let field_uv = vec2<f32>(
        input.uv.x / params.world_size.x + 0.5,
        0.5 - input.uv.y / params.world_size.y
    );

    var blended_color = vec3<f32>(0.0);
    var total_weight = 0.0;
    for (var layer = 0u; layer < 10u; layer += 1u) {
        let weight = textureSample(terrain_weights, weight_sampler, field_uv, layer).r;
        if (weight > 0.0) {
            let repetition_scale = params.repetition_scales[layer / 4u][layer % 4u];
            let texture_uv = vec2<f32>(
                input.uv.x / (params.tile_size.x * repetition_scale),
                -input.uv.y / (params.tile_size.y * repetition_scale)
            );
            blended_color += textureSample(terrain_textures, terrain_sampler, texture_uv, layer).rgb * weight;
            total_weight += weight;
        }
    }

    if (total_weight <= 0.0) {
        return vec4<f32>(0.0);
    }

    return vec4<f32>(blended_color / total_weight, 1.0);
}
