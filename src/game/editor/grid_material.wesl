import bevy_sprite_render::mesh2d::{
    functions as mesh_functions,
    view_bindings::view,
    vertex_output::VertexOutput,
};

const TILE_SIZE: u32 = 8;

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> viewport_pixels_per_position_unit: vec2<f32>;

fn get_distance_from_edge(in: VertexOutput, viewport_pixels_offset: vec2<f32>) -> vec2<f32> {
    let tile = vec2<f32>(in.world_position.xy + (viewport_pixels_offset / viewport_pixels_per_position_unit)) / 8. + vec2(0.5);
    let distance_from_tile_edge = fract(tile);
    return distance_from_tile_edge;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    if viewport_pixels_per_position_unit.x < 1. || viewport_pixels_per_position_unit.y < 1. {
        discard;
    }

    let this_distance = get_distance_from_edge(in, vec2(0., 0.));

    let right_distance = get_distance_from_edge(in, vec2(-1., 0.));
    let bottom_distance = get_distance_from_edge(in, vec2(0., -1.));

    if this_distance.x > right_distance.x && this_distance.y > bottom_distance.y {
        discard;
    }

    var opacity = 0.7;
    if viewport_pixels_per_position_unit.x < 2. || viewport_pixels_per_position_unit.y < 2. {
        opacity = 0.4;
    }

    return vec4<f32>(0., 0., 0., opacity);
}
