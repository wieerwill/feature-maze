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
    brightness_frequency: f32,
    brightness_strength: f32,
    brightness_seed: u32,
    diagnostic_mode: u32,
    diagnostic_index: u32,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(4) var<uniform> params: TerrainBlendParams;

fn lattice_noise(cell: vec2<i32>, seed: u32) -> f32 {
    var hash = seed ^ (bitcast<u32>(cell.x) * 0x9e3779b9u) ^ (bitcast<u32>(cell.y) * 0x85ebca6bu);
    hash = hash ^ (hash >> 16u);
    hash = hash * 0x7feb352du;
    hash = hash ^ (hash >> 15u);
    hash = hash * 0x846ca68bu;
    hash = hash ^ (hash >> 16u);
    return f32(hash >> 8u) / 16777215.0 * 2.0 - 1.0;
}

fn smooth_noise(position: vec2<f32>, seed: u32) -> f32 {
    let lattice = floor(position);
    let cell = vec2<i32>(lattice);
    let fraction = position - lattice;
    let smooth_fraction = fraction * fraction * (vec2<f32>(3.0) - 2.0 * fraction);
    let top_left = lattice_noise(cell, seed);
    let top_right = lattice_noise(cell + vec2<i32>(1, 0), seed);
    let bottom_left = lattice_noise(cell + vec2<i32>(0, 1), seed);
    let bottom_right = lattice_noise(cell + vec2<i32>(1, 1), seed);
    let top = top_left * (1.0 - smooth_fraction.x) + top_right * smooth_fraction.x;
    let bottom = bottom_left * (1.0 - smooth_fraction.x) + bottom_right * smooth_fraction.x;
    return top * (1.0 - smooth_fraction.y) + bottom * smooth_fraction.y;
}

fn semantic_terrain_color(layer: u32) -> vec3<f32> {
    switch layer {
        case 0u: { return vec3<f32>(0.19120, 0.50888, 0.11444); }
        case 1u: { return vec3<f32>(0.17144, 0.30054, 0.10462); }
        case 2u: { return vec3<f32>(0.07036, 0.12477, 0.04818); }
        case 3u: { return vec3<f32>(0.25818, 0.13287, 0.06848); }
        case 4u: { return vec3<f32>(0.10462, 0.34670, 0.64448); }
        case 5u: { return vec3<f32>(0.36131, 0.19807, 0.08023); }
        case 6u: { return vec3<f32>(0.18782, 0.25016, 0.07421); }
        case 7u: { return vec3<f32>(0.37124, 0.12214, 0.04818); }
        case 8u: { return vec3<f32>(0.11444, 0.32314, 0.18782); }
        case 9u: { return vec3<f32>(0.25016, 0.29614, 0.08438); }
        default: { return vec3<f32>(1.0); }
    }
    return vec3<f32>(1.0);
}

@fragment
fn fragment(input: TerrainBlendVertexOutput) -> @location(0) vec4<f32> {
    let field_uv = vec2<f32>(
        input.uv.x / params.world_size.x + 0.5,
        0.5 - input.uv.y / params.world_size.y
    );

    var blended_color = vec3<f32>(0.0);
    var flat_color = vec3<f32>(0.0);
    var total_weight = 0.0;
    var largest_weight = 0.0;
    var dominant_layer = 0u;
    for (var layer = 0u; layer < 10u; layer += 1u) {
        let weight = textureSample(terrain_weights, weight_sampler, field_uv, layer).r;
        if (weight > 0.0) {
            if (params.diagnostic_mode > 0u) {
                if (weight > largest_weight) {
                    largest_weight = weight;
                    dominant_layer = layer;
                }
                flat_color += semantic_terrain_color(layer) * weight;
            }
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

    if (params.diagnostic_mode == 1u) {
        return vec4<f32>(semantic_terrain_color(dominant_layer), 1.0);
    }
    if (params.diagnostic_mode == 2u) {
        let weight = textureSample(
            terrain_weights,
            weight_sampler,
            field_uv,
            params.diagnostic_index
        ).r;
        return vec4<f32>(vec3<f32>(weight), 1.0);
    }
    if (params.diagnostic_mode == 3u) {
        return vec4<f32>(flat_color / total_weight, 1.0);
    }

    var brightness = 1.0;
    if (params.brightness_frequency > 0.0 && params.brightness_strength > 0.0) {
        let noise_position = input.uv / params.tile_size * params.brightness_frequency;
        brightness += smooth_noise(noise_position, params.brightness_seed) * params.brightness_strength;
    }
    return vec4<f32>((blended_color / total_weight) * brightness, 1.0);
}
