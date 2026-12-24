use crate::prelude::*;

#[derive(Clone, Debug, PartialEq, Reflect, InspectorOptions)]
pub struct Tiles {
    size: TileCoords,
    tiles: Vec<u8>,
}
impl Tiles {
    pub fn new(size: TileCoords) -> Self {
        assert!(size.x > 0);
        assert!(size.y > 0);

        let total_tiles = size.x as usize * size.y as usize;
        let total_bytes = total_tiles.div_ceil(8);
        Self {
            size,
            tiles: vec![0; total_bytes],
        }
    }

    pub fn pos_to_index_and_mask(&self, pos: TileCoords) -> (usize, u8) {
        let bit_position = pos.y * self.size.x + pos.x;
        let index = (bit_position as usize) >> 3;
        let bit = bit_position as u8 & 0b111;
        let mask = 1 << (7 - bit);
        (index, mask)
    }

    /// Checks the tile at `pos`. `(0, 0)` is the bottom-left.
    pub fn check(&self, pos: TileCoords) -> bool {
        if pos.x < 0 || pos.y < 0 || pos.x >= self.size.x || pos.y >= self.size.y {
            return false;
        }

        let (index, mask) = self.pos_to_index_and_mask(pos);
        self.tiles[index] & mask != 0
    }

    /// Checks the collision at `pos`. `(0, 0)` is the bottom-left.
    pub fn set(&mut self, pos: TileCoords, collision: bool) {
        if pos.x < 0 || pos.y < 0 || pos.x >= self.size.x || pos.y >= self.size.y {
            return;
        }

        let (index, mask) = self.pos_to_index_and_mask(pos);
        if collision {
            self.tiles[index] |= mask;
        } else {
            self.tiles[index] &= !mask;
        }
    }
}

/// A grid of collidable tiles
#[derive(Clone, Debug, PartialEq, Reflect)]
pub struct Grid {
    bottom_left: Position,
    /// From bottom left to top right, each bit marks whether that cell is
    /// collidable or not
    tiles: Arc<Tiles>,
}
impl Grid {
    pub fn new(bottom_left: Position, tiles: Tiles) -> Self {
        Self {
            bottom_left,
            tiles: Arc::new(tiles),
        }
    }

    pub fn pos_to_tile_pos(&self, position: Position) -> Option<TileCoords> {
        let point = self.pos_to_tile_pos_oob(position);
        if point.x < 0
            || point.y < 0
            || point.x >= self.tiles.size.x
            || point.y >= self.tiles.size.y
        {
            None
        } else {
            Some(point)
        }
    }

    /// Allows for out-of-bounds positions
    pub fn pos_to_tile_pos_oob(&self, position: Position) -> TileCoords {
        let relative_to_bottom_left = position - self.bottom_left;
        TileCoords(
            (relative_to_bottom_left.as_raw() / TILE_SIZE_F)
                .floor()
                .as_ivec2(),
        )
    }

    /// Checks the tile at `tile_pos`. `(0, 0)` is the bottom-left.
    pub fn check_tile(&self, tile_pos: TileCoords) -> bool {
        self.tiles.check(tile_pos)
    }

    /// Sets the collision at `tile_pos`. `(0, 0)` is the bottom-left.
    pub fn set_tile(&mut self, tile_pos: TileCoords, collision: bool) {
        if self.check_tile(tile_pos) == collision {
            return;
        }

        let tiles = Arc::make_mut(&mut self.tiles);
        tiles.set(tile_pos, collision);
    }

    pub fn check(&self, pos: Position) -> bool {
        self.pos_to_tile_pos(pos)
            .map(|tile_pos| self.check_tile(tile_pos))
            .unwrap_or(false)
    }

    pub fn top_right(&self) -> Position {
        self.bottom_left + self.tiles.size.top_right_position()
    }
}

impl AnyCollider for Grid {
    fn render(&self, gizmos: &mut Gizmos, color: Color) {
        for y in 0..self.tiles.size.y {
            for x in 0..self.tiles.size.x {
                let coords = TileCoords(ivec2(x, y));
                if self.tiles.check(coords) {
                    gizmos.rect_2d(
                        (self.bottom_left
                            + coords.as_pixels().as_vec2()
                            // above would be the bottom left but we need to specify the center
                            + Vec2::splat(TILE_SIZE_F / 2.))
                        .as_raw(),
                        vec2(7.75, 7.75),
                        color,
                    );
                }
            }
        }
    }

    fn top(&self) -> f32 {
        self.top_right().as_raw().y
    }
    fn bottom(&self) -> f32 {
        self.bottom_left.as_raw().y
    }
    fn left(&self) -> f32 {
        self.bottom_left.as_raw().x
    }
    fn right(&self) -> f32 {
        self.top_right().as_raw().x
    }

    fn offset(&self, offset: Vec2) -> Self {
        Self {
            bottom_left: self.bottom_left + offset,
            tiles: Arc::clone(&self.tiles),
        }
    }

    fn intersects_rect(&self, rect: Rectangle) -> bool {
        let bottom_left = self.pos_to_tile_pos_oob(Position::new(vec2(rect.left(), rect.bottom())));
        let top_right =
            self.pos_to_tile_pos_oob(Position::new(vec2(rect.right() - 1., rect.top() - 1.)));

        let mut start_x = bottom_left.x;
        let mut start_y = bottom_left.y;
        let mut width = top_right.x - start_x + 1;
        let mut height = top_right.y - start_y + 1;

        if start_x < 0 {
            width += start_x;
            start_x = 0;
        }
        if start_y < 0 {
            height += start_y;
            start_y = 0;
        }
        width = width.min(self.tiles.size.x - start_x);
        height = height.min(self.tiles.size.y - start_y);

        for y in start_y..(start_y + height) {
            for x in start_x..(start_x + width) {
                let tile_pos = TileCoords(ivec2(x, y));
                if self.check_tile(tile_pos) {
                    return true;
                }
            }
        }
        false
    }

    fn intersects_circle(&self, _circle: Circle) -> bool {
        todo!()
    }

    fn intersects_grid(&self, _grid: &Grid) -> bool {
        todo!()
    }

    fn intersects_point(&self, point: Vec2) -> bool {
        self.check(Position::new(point))
    }

    fn intersects_line(&self, line: Line) -> bool {
        line.intersection_iterative(self)
    }
}
