@if(TONEMAP_IN_SHADER)
import bevy_core_pipeline::tonemapping;
@if(SRGB_OUTPUT)
import bevy_render::color_operations::linear_to_srgb;
@if(OKLAB_OUTPUT)
import bevy_render::color_operations::linear_rgb_to_oklab;

import bevy_render::color_operations::srgb_to_linear;
import bevy_sprite_render::mesh2d::{
    functions as mesh_functions,
    view_bindings::view,
    vertex_output::VertexOutput,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var tile_data: texture_2d<u32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var<uniform> position: vec2<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var<uniform> outside_is_solid: u32;
// @group(constants::MATERIAL_BIND_GROUP) @binding(3) var<storage> tileset: array<array<u32>, 255>;
// @group(constants::MATERIAL_BIND_GROUP) @binding(4) var<storage> tileset_info: array<u32, 255>;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let tilemap_size = textureDimensions(tile_data, 0);
    let tile_uv = in.uv * vec2<f32>(tilemap_size);
    var tile_coord = clamp(vec2<u32>(floor(tile_uv)), vec2<u32>(0), tilemap_size - 1);
    var local_uv = tile_uv - vec2<f32>(tile_coord);

    tile_coord.y = tilemap_size.y - 1 - tile_coord.y;
    let data = textureLoad(tile_data, tile_coord, 0).r;

    return vec4(1.0, 1.0, 0.0, f32(data));
}
