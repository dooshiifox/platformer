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
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var<storage> random_seed: u32;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var<storage> outside_is_solid: u32;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var tilesets: binding_array<texture_2d<f32>, 255>;
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var<storage> tileset_info: array<array<array<u32, 16>, 256>>;
@group(constants::MATERIAL_BIND_GROUP) @binding(5) var<storage> tileset_info_indexes: array<u32, 255>;

const TILE_SIZE: u32 = 8;

fn is_tile_solid(tile_coord: vec2<i32>) -> bool {
    let tilemap_size = textureDimensions(tile_data, 0);
    if tile_coord.x < 0 || tile_coord.y < 0 || tile_coord.x >= i32(tilemap_size.x) || tile_coord.y >= i32(tilemap_size.y) {
        return outside_is_solid != 0;
    }

    return textureLoad(tile_data, tile_coord, 0).r != 0;
}
fn get_tileset_tile_at(tile_coord: vec2<u32>) -> vec2<u32> {
    let tilemap_size = textureDimensions(tile_data, 0);

    let tileset_index = textureLoad(tile_data, tile_coord, 0).r;
    let tile_coord_i = vec2<i32>(tile_coord);
    let tl = is_tile_solid(tile_coord_i + vec2<i32>(-1, 1));
    let tc = is_tile_solid(tile_coord_i + vec2<i32>(0, 1));
    let tr = is_tile_solid(tile_coord_i + vec2<i32>(1, 1));
    let ml = is_tile_solid(tile_coord_i + vec2<i32>(-1, 0));
    let mr = is_tile_solid(tile_coord_i + vec2<i32>(1, 0));
    let bl = is_tile_solid(tile_coord_i + vec2<i32>(-1, -1));
    let bc = is_tile_solid(tile_coord_i + vec2<i32>(0, -1));
    let br = is_tile_solid(tile_coord_i + vec2<i32>(1, -1));

    let index = (u32(tl) << 7)
				+ (u32(tc) << 6)
				+ (u32(tr) << 5)
				+ (u32(ml) << 4)
				+ (u32(mr) << 3)
				+ (u32(bl) << 2)
				+ (u32(bc) << 1)
				+ (u32(br) << 0);
    let possible_tiles = tileset_info[tileset_info_indexes[tileset_index - 1]][index];
    var possible_tiles_count: u32 = 0;
    for (var i = 0; i < 16; i = i + 1) {
        if possible_tiles[i] != 0xFFFFFFFF {
            possible_tiles_count = possible_tiles_count + 1;
        }
    }
    let rand = random_number_at_coord(tile_coord) % possible_tiles_count;

    var rand_tiles_count: u32 = 0;
    for (var i = 0; i < 16; i = i + 1) {
        if possible_tiles[i] != 0xFFFFFFFF {
            if rand_tiles_count == rand {
                let tile = possible_tiles[i];
                let tile_vec2 = vec2<u32>(tile >> 8, tile & 0xFF);
                return tile_vec2 * 8;
            }
            rand_tiles_count = rand_tiles_count + 1;
        }
    }

    let tile = possible_tiles[0];
    let tile_vec2 = vec2<u32>(tile >> 8, tile & 0xFF);
    return tile_vec2 * 8;
}
fn random_number_at_coord(tile_coord: vec2<u32>) -> u32 {
    // keep in sync with the rust file
    return (random_seed * 7121) + (tile_coord.x * 7283) + (tile_coord.y * 6311);
}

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
    let tileset_coord = get_tileset_tile_at(tile_coord);
    let tileset_uv = vec2<u32>(floor(local_uv * f32(TILE_SIZE)));
    let tileset_total = tileset_coord + tileset_uv;
    let tileset_size = textureDimensions(tileset);
    if tileset_total.x < 0 || tileset_total.y < 0 || tileset_total.x >= tileset_size.x || tileset_total.y >= tileset_size.y {
        return vec4<f32>(1.0, 0.0, 1.0, 1.0);
    }
    let pixel = textureLoad(tileset, tileset_total, 0);
    return vec4<f32>(pixel);
}
