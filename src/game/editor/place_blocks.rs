use crate::{
    game::level::{LevelParent, RoomParent, room::FgTiles, tilemap::Tilemap},
    prelude::*,
};

component!(
    /// A marker for the entity used to indicate where a block will be placed.
    pub struct EditorGhostBlock;
);

pub fn spawn_ghost_block(
    event: On<PointerEnter>,
    mut commands: Commands,
    level: Single<Entity, With<LevelParent>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let mesh = meshes.add(bevy::prelude::Rectangle::new(TILE_SIZE_F, TILE_SIZE_F));
    let material = materials.add(Color::srgba(1., 1., 1., 0.1));

    commands.spawn((
        Position::new(event.hit.position.unwrap_or_default().xy()).tile_aligned(),
        Depth::FgTileGhostBlock,
        Mesh2d(mesh),
        MeshMaterial2d::<ColorMaterial>(material),
        EditorGhostBlock,
        ChildOf(level.entity()),
    ));
}
pub fn update_ghost_block(
    event: On<PointerMove>,
    mut existing_ghosts: Query<&mut Position, With<EditorGhostBlock>>,
) {
    for mut pos in existing_ghosts.iter_mut() {
        *pos = Position::new(event.hit.position.unwrap_or_default().xy()).tile_aligned();
    }
}
pub fn despawn_ghost_blocks(
    _event: On<PointerLeave>,
    mut commands: Commands,
    existing_ghosts: Query<Entity, With<EditorGhostBlock>>,
) {
    for entity in existing_ghosts {
        commands.entity(entity).despawn();
    }
}

pub fn start_placing_blocks(
    event: On<PointerPress>,
    levels: Res<Assets<Level>>,
    level: Single<&LevelParent>,
    mut state: ResMut<NextState<EditState>>,
    mut writer: MessageWriter<PlaceBlockMessage>,
) {
    if event.button != PointerButton::Primary {
        return;
    }
    let pos: Position = event.hit.position.unwrap().xy().into();

    let Some(level): Option<&Level> = levels.get(&level.0) else {
        return;
    };
    // is the item below the cursor part of a room?
    // if so, should we start deleting or placing blocks?
    let Some((_, room)) = level.room_at(pos) else {
        return;
    };
    let is_air = room.get(pos.to_tile_coords()) == 0;
    let tile_to_place = if is_air { 2 } else { 0 };
    writer.write(PlaceBlockMessage {
        pos: pos.to_tile_coords(),
        block: tile_to_place,
    });
    state.set(EditState::PlacingBlocks(tile_to_place))
}
pub fn move_place_blocks(
    event: On<PointerMove>,
    state: Res<State<EditState>>,
    mut last_position: Local<Position>,
    mut writer: MessageWriter<PlaceBlockMessage>,
) {
    let pos = Position::new(event.hit.position.unwrap_or_default().xy());
    let EditState::PlacingBlocks(block) = state.get() else {
        *last_position = pos;
        return;
    };

    // this could be optimised but i cant be bothered ngl
    /// A placement will be made every n pixels travelled between last frame and
    /// this frame
    const PIXELS_TO_CHECK: f32 = 4.;
    let difference = pos - *last_position;
    if difference != Position::new(vec2(0., 0.)) {
        let steps = (difference.length() / PIXELS_TO_CHECK) as usize;
        let step_distance = difference / (steps as f32);
        let mut interpolated_pos = *last_position;
        for _ in 0..steps {
            writer.write(PlaceBlockMessage {
                pos: interpolated_pos.to_tile_coords(),
                block: *block,
            });
            interpolated_pos += step_distance;
        }
    }

    writer.write(PlaceBlockMessage {
        pos: pos.to_tile_coords(),
        block: *block,
    });

    *last_position = pos;
}
pub fn stop_placing_blocks(
    event: On<PointerRelease>,
    current_state: Res<State<EditState>>,
    mut next_state: ResMut<NextState<EditState>>,
) {
    if event.button != PointerButton::Primary {
        return;
    }
    if !matches!(current_state.get(), EditState::PlacingBlocks(_)) {
        return;
    }
    next_state.set(EditState::Neutral);
}

#[derive(Message, Copy, Clone, PartialEq, Debug)]
pub struct PlaceBlockMessage {
    pub pos: TileCoords,
    pub block: u8,
}
impl PlaceBlockMessage {
    pub fn process(
        mut messages: MessageReader<PlaceBlockMessage>,
        mut levels: ResMut<Assets<Level>>,
        level: Single<&LevelParent>,
        rooms: Query<(Entity, &RoomParent)>,
        mut collision_tiles: Query<(&mut Collider, &ChildOf, &mut Tilemap), With<FgTiles>>,
    ) {
        // my ide cant infer this type for some reason
        let Some(mut level): Option<bevy::asset::AssetMut<'_, Level>> = levels.get_mut(&level.0)
        else {
            return;
        };

        for place_block in messages.read() {
            let Some((room_id, room)) = level.room_at_mut(place_block.pos.to_pixel_position())
            else {
                continue;
            };
            let current_block = room.get(place_block.pos);
            if current_block == place_block.block {
                continue;
            }

            let relative_tile_pos = place_block.pos - room.bottom_left;
            room.set_relative(relative_tile_pos, place_block.block);

            let Some((room_entity, _)) = rooms
                .iter()
                .find(|(_, room_parent)| room_parent.0 == room_id)
            else {
                continue;
            };

            let Some((mut collider, _, mut tilemap)) = collision_tiles
                .iter_mut()
                .find(|(_, parent, _)| parent.0 == room_entity)
            else {
                continue;
            };

            tilemap.blocks = room.blocks.clone();
            if let Some(grid) = collider
                .shapes
                .iter_mut()
                .find_map(|collider| match collider {
                    crate::physics::collider::Shape::Grid(grid) => Some(grid),
                    _ => None,
                })
            {
                grid.set_tile(relative_tile_pos, place_block.block != 0);
            };
        }
    }
}
