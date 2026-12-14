use crate::{game::level::format::IdMap, physics::position::TileCoords, prelude::*};

#[derive(Debug, Reflect, Clone, PartialEq, InspectorOptions)]
pub struct RoomEntity {
    pub ty: Identifier,
    pub pos: Vec2,
    pub attrs: IdMap,
}

#[derive(Debug, Reflect, Clone, PartialEq, InspectorOptions)]
#[reflect(ReflectInspectorOptions)]
pub struct Room {
    pub name: Arc<str>,
    /// The tiles in the room. Note that this is from the bottom left to the
    /// top right, ie
    /// ```text
    /// 678
    /// 345
    /// 012
    /// ```
    pub blocks: Arc<[u8]>,
    /// The bottom left corner, in tiles.
    pub bottom_left: TileCoords,
    /// The size of the room, in tiles.
    pub size: TileCoords,
    /// All entities
    pub entities: HashMap<u64, RoomEntity>,
    pub extra: IdMap,
}
impl Room {
    /// Gets the index into `self.blocks`. `pos` is in world-space, not relative to the room.
    pub fn get_index(&self, pos: TileCoords) -> usize {
        self.get_relative_index(pos - self.bottom_left)
    }
    /// Gets the index into `self.blocks`. `(0, 0)` corresponds to the bottom-left
    pub fn get_relative_index(&self, pos: TileCoords) -> usize {
        assert!(
            pos.x >= 0 && pos.y >= 0 && pos.x < self.size.x && pos.y < self.size.y,
            "position out of bounds: tried to get position ({}, {})",
            pos.x,
            pos.y
        );
        (pos.y * self.size.x + pos.x) as usize
    }
    /// Gets the block at `pos`. `pos` is in world-space, not relative to the room.
    pub fn get(&self, pos: TileCoords) -> u8 {
        self.blocks[self.get_index(pos)]
    }
    /// Gets the block at `pos`. `(0, 0)` corresponds to the bottom-left
    pub fn get_relative(&self, pos: TileCoords) -> u8 {
        self.blocks[self.get_relative_index(pos)]
    }
    /// Sets the block at `pos`. `(0, 0)` corresponds to the bottom-left
    pub fn set_relative(&mut self, pos: TileCoords, tile: u8) {
        let index = self.get_relative_index(pos);
        if self.blocks[index] == tile {
            // we actually dont need to do anything
            return;
        }
        let blocks = Arc::make_mut(&mut self.blocks);
        blocks[index] = tile;
    }

    pub fn bottom(&self) -> i32 {
        self.bottom_left.y
    }
    pub fn top(&self) -> i32 {
        self.bottom_left.y + self.size.y
    }
    pub fn left(&self) -> i32 {
        self.bottom_left.x
    }
    pub fn right(&self) -> i32 {
        self.bottom_left.x + self.size.x
    }
    pub fn rect(&self) -> Rectangle {
        Rectangle {
            bottom_left: self.bottom_left.to_pixel_position(),
            size: self.size.to_pixel_position().as_raw(),
        }
    }
    pub fn contains_position(&self, pos: Position) -> bool {
        self.rect().intersects_point(pos.as_raw())
    }

    pub fn iter(&self) -> impl Iterator<Item = TileCoords> {
        (self.bottom()..self.top())
            .flat_map(|y| (self.left()..self.right()).map(move |x| TileCoords(ivec2(x, y))))
    }

    pub fn spawn(&self, id: u32, level_parent: Entity, world: &mut World) {
        let room_parent = world
            .spawn((
                Name::new(self.name.to_string()),
                super::RoomParent(id),
                ChildOf(level_parent),
                Position::from_tile_coords(self.bottom_left),
                SolidCollision,
            ))
            .id();

        let mut tiles = crate::physics::grid::Tiles::new(self.size);
        for y in 0..self.size.y {
            for x in 0..self.size.x {
                let pos = TileCoords(ivec2(x, y));
                if self.get_relative(pos) != 0 {
                    tiles.set(pos, true);
                }
            }
        }

        world
            .entity_mut(room_parent)
            .insert(Collider::grid(Position::default(), tiles));
        crate::game::entity::spawn_entities(world, room_parent, &self.entities);
    }
}
