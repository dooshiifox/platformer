use std::num::NonZeroU8;

use crate::prelude::*;

#[derive(Debug, Reflect, Clone, PartialEq, InspectorOptions)]
pub struct RoomEntity {
    pub id: Identifier,
    /// The position of this entity relative to the bottom-left of its room.
    pub pos: Vec2,
    pub attrs: IdMap,
}

pub type RoomId = u32;

#[derive(Debug, Reflect, Clone, PartialEq, InspectorOptions)]
#[reflect(ReflectInspectorOptions)]
pub struct Room {
    pub name: Arc<str>,
    pub tiles: HashMap<NonZeroU8, Identifier>,
    /// The tiles in the room. Note that this is from the bottom left to the
    /// top right, ie
    /// ```text
    /// 678
    /// 345
    /// 012
    /// ```
    ///
    /// Each index is an entry into [`tiles`](Self::tiles).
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
    pub fn get_tile_id(&self, id: u8) -> Option<&Identifier> {
        NonZeroU8::new(id).and_then(|id| self.tiles.get(&id))
    }
    /// If this fails its because theres already the max number of tiles.
    pub fn get_or_insert_tile(&mut self, tile: Option<Identifier>) -> Option<u8> {
        let Some(id) = tile else {
            // None means its air, which always has an index of 0
            return Some(0);
        };

        if let Some((index, _)) = self.tiles.iter().find(|x| x.1 == &id) {
            Some(index.get())
        } else {
            // whats the next available index?
            for i in 1..=u8::MAX {
                let i = NonZeroU8::new(i).expect("its never zero the loop said so");
                if !self.tiles.contains_key(&i) {
                    self.tiles.insert(i, id);
                    return Some(i.get());
                }
            }

            // no available index, all slots filled (?????)
            None
        }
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
        self.bottom_left.y + self.size.y - 1
    }
    pub fn left(&self) -> i32 {
        self.bottom_left.x
    }
    pub fn right(&self) -> i32 {
        self.bottom_left.x + self.size.x - 1
    }
    pub fn bottom_left(&self) -> TileCoords {
        self.bottom_left
    }
    pub fn top_right(&self) -> TileCoords {
        TileCoords(ivec2(self.top(), self.right()))
    }
    pub fn rect(&self) -> Rectangle {
        Rectangle::from_corners(
            Position::from_tile_bottom_left(self.bottom_left()),
            Position::from_tile_top_right(self.top_right()),
        )
    }
    pub fn contains_position(&self, pos: Position) -> bool {
        self.rect().intersects_point(pos.as_raw())
    }

    pub fn iter(&self) -> impl Iterator<Item = TileCoords> {
        (self.bottom()..=self.top())
            .flat_map(|y| (self.left()..=self.right()).map(move |x| TileCoords(ivec2(x, y))))
    }

    pub fn spawn(&self, id: RoomId, level_parent: Entity, world: &mut World) {
        let room_parent = world
            .spawn((
                Name::new(self.name.to_string()),
                super::RoomParent(id),
                ChildOf(level_parent),
                Position::from_tile_bottom_left(self.bottom_left()),
            ))
            .id();

        let tilesets = world.resource::<AssetServer>();
        let mut room_tilesets = HashMap::new();
        for (number, identifier) in &self.tiles {
            // TODO: support real identifiers
            let path = format!("{}.tileset", identifier.path());
            let handle = tilesets.load::<Tileset>(path);
            room_tilesets.insert(*number, handle);
        }

        let fg_tiles = world
            .spawn((
                Tilemap {
                    blocks: self.blocks.clone(),
                    tilesets: room_tilesets,
                    size: self.size,
                    outside_is_solid: true,
                    seed: id,
                },
                FgTiles,
                ChildOf(room_parent),
                Position::default(),
                // center it relative to the parent (so the tiles mesh is also centered).
                // for weird reasons we need to move it over half a tile
                SpriteOffset(self.size.center_position() / 2. - Vec2::splat(TILE_SIZE_F / 2.)),
                SolidCollision,
                Depth::FgTile,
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
            .entity_mut(fg_tiles)
            .insert(Collider::grid(default(), tiles));
        crate::game::entity::spawn_entities(world, room_parent, self.entities.clone());
    }
}

component!(
    /// The foreground tiles of a room.
    pub struct FgTiles;
);
