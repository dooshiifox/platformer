use std::ops::Index;

use crate::{
    level::{Level, TILE_SIZE, format::IdMap},
    prelude::*,
};

#[derive(Debug, Reflect, Clone, PartialEq, InspectorOptions)]
pub struct RoomEntity {
    pub(super) ty: Identifier,
    pub(super) pos: Vec2,
    pub(super) attrs: IdMap,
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
    /// The bottom left corner. Scale by 8 to get the position
    pub bottom_left: IVec2,
    /// The size of the room. Scale by 8 to get the position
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

    pub fn spawn_block(
        &self,
        commands: &mut Commands,
        pos: UVec2,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<ColorMaterial>,
    ) {
        let block = self[pos];

        // air
        if block == 0 {
            return;
        }
        let x = ((pos.x as i32 + self.left()) * TILE_SIZE as i32) as f32;
        let y = ((pos.y as i32 + self.bottom()) * TILE_SIZE as i32) as f32;

        commands.spawn((
            Block,
            Transform::from_xyz(x, y, -1.),
            Mesh2d(meshes.add(bevy::prelude::Rectangle::new(
                TILE_SIZE as f32,
                TILE_SIZE as f32,
            ))),
            MeshMaterial2d::<ColorMaterial>(materials.add(Color::srgb(0.2, 0.2, 0.2))),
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

pub fn spawn(
    state: Res<State<GameState>>,
    levels: Res<Assets<Level>>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut previous_loaded: Local<Option<Handle<Level>>>,
) {
    let GameState::Level { handle, .. } = &**state else {
        *previous_loaded = None;
        return;
    };
    if previous_loaded.as_ref().is_some_and(|x| x == handle) {
        // same level as last frame
        return;
    }
    let Some(level): Option<&Level> = levels.get(handle) else {
        return;
    };
    *previous_loaded = Some(handle.clone());

    let room = level.rooms.first().expect("no rooms");

    let mut tiles = crate::physics::grid::Tiles::new(room.size);
    for y in 0..room.size.y {
        for x in 0..room.size.x {
            let pos = uvec2(x, y);
            let block = room[pos];
            if block != 0 {
                tiles.set(pos, true);
            }
            room.spawn_block(&mut commands, pos, &mut meshes, &mut materials);
        }
    }

    let center = (room.bottom_left.as_vec2() + room.size.as_vec2() / 2.) * 8.;
    commands.spawn((Collider::grid(center, tiles), SolidCollision));
}
