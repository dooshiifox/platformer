use std::ops::Index;

use crate::{game::level::format::IdMap, prelude::*};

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
    /// The bottom left corner. Scale by TILE_SIZE to get the position
    pub bottom_left: IVec2,
    /// The size of the room. Scale by TILE_SIZE to get the position
    pub size: UVec2,
    /// All entities
    pub entities: HashMap<u64, RoomEntity>,
    pub extra: IdMap,
}
impl Room {
    pub fn get_index(&self, pos: IVec2) -> usize {
        self.get_relative_index((pos - self.bottom_left).as_uvec2())
    }
    /// Gets the index into `self.blocks`. Note that `pos` is relative to the
    /// bottom left.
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

    pub fn spawn_block(&self, world: &mut World, parent: Entity, pos: UVec2) {
        let block = self[pos];

        // air
        if block == 0 {
            return;
        }

        let pos_scaled = (pos * TILE_SIZE).as_vec2();

        let mut meshes = world.resource_mut::<Assets<Mesh>>();
        let mesh = meshes.add(bevy::prelude::Rectangle::new(TILE_SIZE_F, TILE_SIZE_F));

        let mut materials = world.resource_mut::<Assets<ColorMaterial>>();
        let material = materials.add(Color::srgb(0.2, 0.2, 0.2));

        world.spawn((
            Block,
            Transform::from_translation(pos_scaled.extend(-1.)),
            Mesh2d(mesh),
            MeshMaterial2d::<ColorMaterial>(material),
            ChildOf(parent),
        ));
    }
}

impl Index<UVec2> for Room {
    type Output = u8;

    fn index(&self, index: UVec2) -> &Self::Output {
        &self.blocks[self.get_relative_index(index)]
    }
}

impl Index<IVec2> for Room {
    type Output = u8;

    fn index(&self, index: IVec2) -> &Self::Output {
        &self.blocks[self.get_index(index)]
    }
}

component!(
    /// An interactible block in the world
    #[require(Name::new("Block"))]
    pub struct Block;
);
