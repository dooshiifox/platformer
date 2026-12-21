import bevy_sprite_render::mesh2d::{
    functions as mesh_functions,
    view_bindings::view,
    vertex_output::VertexOutput,
};

const TILE_SIZE: u32 = 8;

struct Room {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<storage> rooms: array<Room>;

fn is_world_pos_in_room(pos: vec2<i32>) -> bool {
    let len = arrayLength(&rooms);
    for (var i: u32 = 0; i < len; i = i + 1) {
        let room = rooms[i];
        if pos.x >= room.left && pos.y >= room.bottom && pos.x <= room.right && pos.y <= room.top {
            return true;
        }
    }

    return false;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let pos = vec2<i32>(round(in.world_position.xy / f32(TILE_SIZE)));
    if is_world_pos_in_room(pos) {
        discard;
    }

    return vec4<f32>(0., 0., 0., 0.6);
}
