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

enable wgpu_binding_array;

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var tile_data: texture_2d<u32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var<storage> position: vec2<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var<storage> outside_is_solid: u32;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var tilesets: binding_array<texture_2d<f32>, 255>;
// @group(constants::MATERIAL_BIND_GROUP) @binding(5) var<storage> tileset_info: array<array<array<u32>, 256>, 255>;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let tilemap_size = textureDimensions(tile_data, 0);
    let tile_uv = in.uv * vec2<f32>(tilemap_size);
    var tile_coord = clamp(vec2<u32>(floor(tile_uv)), vec2<u32>(0), tilemap_size - 1);
    var local_uv = tile_uv - vec2<f32>(tile_coord);

    tile_coord.y = tilemap_size.y - 1 - tile_coord.y;
    let data = textureLoad(tile_data, tile_coord, 0).r;

    if data == 0 {
        discard;
    }

    let tileset = tilesets[data - 1];
    let tileset_coords = vec2<u32>(floor(local_uv * 8));
    let tileset_size = textureDimensions(tileset);
    if tileset_coords.x < 0 || tileset_coords.y < 0 || tileset_coords.x >= tileset_size.x || tileset_coords.y >= tileset_size.y {
        return vec4<f32>(1.0, 0.0, 1.0, 1.0);
    }
    let pixel = textureLoad(tileset, tileset_coords, 0);
    return vec4<f32>(pixel);
}
