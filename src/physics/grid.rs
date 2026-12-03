use crate::prelude::*;

#[derive(Clone, Debug, PartialEq, Reflect, InspectorOptions)]
pub struct Tiles {
    size: UVec2,
    tiles: Vec<u8>,
}
impl Tiles {
    pub fn new(size: UVec2) -> Self {
        let total_tiles = size.x as usize * size.y as usize;
        let total_bytes = total_tiles.div_ceil(8);
        Self {
            size,
            tiles: vec![0; total_bytes],
        }
    }

    pub fn pos_to_index_and_mask(&self, pos: UVec2) -> (usize, u8) {
        let bit_position = pos.y * self.size.x + pos.x;
        let index = (bit_position as usize) >> 3;
        let bit = bit_position as u8 & 0b111;
        let mask = 1 << (7 - bit);
        (index, mask)
    }

    pub fn check(&self, pos: UVec2) -> bool {
        if pos.x >= self.size.x || pos.y >= self.size.y {
            return false;
        }

        let (index, mask) = self.pos_to_index_and_mask(pos);
        self.tiles[index] & mask != 0
    }

    pub fn set(&mut self, pos: UVec2, collision: bool) {
        if pos.x >= self.size.x || pos.y >= self.size.y {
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
    center: Vec2,
    /// From bottom left to top right, each bit marks whether that cell is
    /// collidable or not
    tiles: Arc<Tiles>,
}
impl Grid {
    pub fn new(center: Vec2, tiles: Tiles) -> Self {
        Self {
            center,
            tiles: Arc::new(tiles),
        }
    }

    pub fn pos_to_tile_pos(&self, position: Position) -> Option<UVec2> {
        let point = self.pos_to_tile_pos_oob(position);
        if point.x < 0
            || point.y < 0
            || point.x >= self.tiles.size.x as i32
            || point.y >= self.tiles.size.y as i32
        {
            None
        } else {
            Some(uvec2(point.x as u32, point.y as u32))
        }
    }

    /// Allows for out-of-bounds positions
    pub fn pos_to_tile_pos_oob(&self, position: Position) -> IVec2 {
        let pos_relative_to_bottom_left = position - vec2(self.left(), self.bottom());
        (pos_relative_to_bottom_left / TILE_SIZE_F).to_point_i32()
    }

    pub fn check_tile(&self, tile_pos: UVec2) -> bool {
        self.tiles.check(tile_pos)
    }

    // pub fn set_tile_pos(&mut self, tile_pos: UVec2, collision: bool) {
    //     if self.check_tile(tile_pos) == collision {
    //         return;
    //     }
    //
    //     let tiles = Arc::make_mut(&mut self.tiles);
    //     tiles.set(tile_pos, collision);
    // }

    pub fn check(&self, pos: Position) -> bool {
        self.pos_to_tile_pos(pos)
            .map(|tile_pos| self.check_tile(tile_pos))
            .unwrap_or(false)
    }

    // pub fn set(&mut self, pos: Position, collision: bool) {
    //     let Some(tile_pos) = self.pos_to_tile_pos(pos) else {
    //         return;
    //     };
    //     self.set_tile_pos(tile_pos, collision)
    // }
}

impl AnyCollider for Grid {
    fn render(&self, gizmos: &mut Gizmos, color: Color) {
        let bottom_left = vec2(self.left(), self.bottom());
        for y in 0..self.tiles.size.y {
            for x in 0..self.tiles.size.x {
                if self.tiles.check(uvec2(x, y)) {
                    let position = bottom_left + vec2(x as f32, y as f32) * TILE_SIZE_F;
                    gizmos.rect_2d(position, vec2(7.75, 7.75), color);
                }
            }
        }
    }

    fn top(&self) -> f32 {
        self.center.y + (self.tiles.size.y * TILE_SIZE) as f32 / 2.
    }
    fn bottom(&self) -> f32 {
        self.center.y - (self.tiles.size.y * TILE_SIZE) as f32 / 2.
    }
    fn left(&self) -> f32 {
        self.center.x - (self.tiles.size.x * TILE_SIZE) as f32 / 2.
    }
    fn right(&self) -> f32 {
        self.center.x + (self.tiles.size.x * TILE_SIZE) as f32 / 2.
    }

    fn offset(&self, offset: Vec2) -> Self {
        Self {
            center: offset + self.center,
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
        width = width.min(self.tiles.size.x as i32 - start_x);
        height = height.min(self.tiles.size.y as i32 - start_y);

        for y in start_y..(start_y + height) {
            for x in start_x..(start_x + width) {
                if self.check_tile(uvec2(x as u32, y as u32)) {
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

    fn intersects_line(&self, _line: Line) -> bool {
        todo!()
    }
}
