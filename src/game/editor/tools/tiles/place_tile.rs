use crate::{
    game::level::{LevelParent, RoomParent, room::FgTiles, tilemap::Tilemap},
    prelude::*,
};

pub struct PlaceTilePlugin;
impl Plugin for PlaceTilePlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<PlaceTileMessage>().add_systems(
            Update,
            PlaceTileMessage::process
                .before(crate::game::level::tilemap::Tilemap::update)
                .run_in_editor(),
        );
    }
}

#[derive(Message, Copy, Clone, PartialEq, Debug)]
pub struct PlaceTileMessage {
    pub pos: TileCoords,
    pub tile: u8,
}
impl PlaceTileMessage {
    pub fn process(
        mut messages: MessageReader<PlaceTileMessage>,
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
            let current_tile = room.get(place_block.pos);
            if current_tile == place_block.tile {
                continue;
            }

            let relative_tile_pos = place_block.pos - room.bottom_left;
            room.set_relative(relative_tile_pos, place_block.tile);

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
                grid.set_tile(relative_tile_pos, place_block.tile != 0);
            };
        }
    }
}
