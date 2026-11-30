use std::ops::{Index, IndexMut};

use crate::{level::block::BlockType, prelude::*};

#[derive(Debug, Reflect, Clone, PartialEq, InspectorOptions)]
struct GameEntity {
    ty: Identifier,
    position: Vec2,
    attrs: HashMap<Identifier, String>,
}
impl GameEntity {
    pub fn get_str(&self, id: &Identifier) -> Option<&String> {
        self.attrs.get(id)
    }

    pub fn get<T: FromStr>(&self, id: &Identifier) -> Option<Result<T, T::Err>> {
        self.get_str(id).map(|s| s.parse())
    }
}

#[derive(Debug, Reflect, Clone, PartialEq, InspectorOptions)]
#[reflect(ReflectInspectorOptions)]
pub struct Room {
    name: String,
    blocks: Vec<BlockType>,
    /// The bottom left corner. Scale by 8 to get the position
    bottom_left: IVec2,
    /// The size of the room. Scale by 8 to get the position
    size: UVec2,
    /// All entities
    entities: HashMap<u64, GameEntity>,
}
impl Room {
    pub fn new(name: impl ToString, width: u32, height: u32) -> Room {
        Room {
            name: name.to_string(),
            blocks: vec![BlockType::Air; (height * width) as usize],
            bottom_left: ivec2(-2, -10),
            size: uvec2(width, height),
            entities: default(),
        }
    }

    pub fn get_index(&self, pos: IVec2) -> usize {
        self.get_relative_index((pos - self.bottom_left).as_uvec2())
    }
    pub fn get_relative_index(&self, pos: UVec2) -> usize {
        pos.y as usize * self.size.x as usize + pos.x as usize
    }

    pub fn bottom(&self) -> i32 {
        self.bottom_left.y
    }
    pub fn top(&self) -> i32 {
        self.bottom_left.y + self.size.y as i32
    }
    pub fn left(&self) -> i32 {
        self.bottom_left.x
    }
    pub fn right(&self) -> i32 {
        self.bottom_left.x + self.size.x as i32
    }

    pub fn iter(&self) -> impl Iterator<Item = IVec2> {
        (self.bottom()..self.top())
            .flat_map(|y| (self.left()..self.right()).map(move |x| ivec2(x, y)))
    }
}

impl Index<UVec2> for Room {
    type Output = BlockType;

    fn index(&self, index: UVec2) -> &Self::Output {
        &self.blocks[self.get_relative_index(index)]
    }
}
impl IndexMut<UVec2> for Room {
    fn index_mut(&mut self, index: UVec2) -> &mut Self::Output {
        let index = self.get_relative_index(index);
        &mut self.blocks[index]
    }
}

impl Index<IVec2> for Room {
    type Output = BlockType;

    fn index(&self, index: IVec2) -> &Self::Output {
        &self.blocks[self.get_index(index)]
    }
}
impl IndexMut<IVec2> for Room {
    fn index_mut(&mut self, index: IVec2) -> &mut Self::Output {
        let index = self.get_index(index);
        &mut self.blocks[index]
    }
}

// pub fn spawn(
//     room: Res<Room>,
//     mut commands: Commands,
//     mut meshes: ResMut<Assets<Mesh>>,
//     mut materials: ResMut<Assets<ColorMaterial>>,
// ) {
//     let mut tiles = crate::physics::grid::Tiles::new(room.size);
//     for pos in room.iter() {
//         let block = room[pos];
//         if block == BlockType::Basic {
//             tiles.set((pos - room.bottom_left).as_uvec2(), true);
//         }
//         block.spawn(&mut commands, pos.x, pos.y, &mut meshes, &mut materials);
//     }
//
//     let center = (room.bottom_left.as_vec2() + room.size.as_vec2() / 2.) * 8.;
//     commands.spawn((Collider::grid(center, tiles), SolidCollision));
// }
