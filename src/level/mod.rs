pub mod player;

use std::{
    ops::{Index, IndexMut},
    str::FromStr,
};

use crate::prelude::*;

pub const TILE_SIZE: u32 = 8;

pub struct LevelPlugin;
impl Plugin for LevelPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn.after(crate::ui::setup_camera))
            .add_plugins(player::PlayerPlugin)
            .insert_resource(Room::from_str(include_str!("../../assets/level.room")).unwrap());
    }
}

component!(
    /// An interactible block in the world
    #[require(Name::new("Block"))]
    pub struct Block;
);
component!(
    /// Spikes that instantly kill the player.
    #[require(KillCollision, Collider::rectangle(TILE_SIZE as f32, 4.), Name::new("Spikes"))]
    pub struct Spikes;
);

#[derive(Resource, Debug, Reflect, Clone, PartialEq, Eq, Ord, PartialOrd, Default, Copy, Hash)]
enum BlockType {
    #[default]
    Air,
    Basic,
    Spikes,
}
impl BlockType {
    pub fn spawn(
        self,
        commands: &mut Commands,
        x: i32,
        y: i32,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<ColorMaterial>,
    ) {
        let x = (x * TILE_SIZE as i32) as f32;
        let y = (y * TILE_SIZE as i32) as f32;

        match self {
            BlockType::Air => return,
            BlockType::Basic => commands.spawn((
                Block,
                Transform::from_xyz(x, y, -1.),
                Mesh2d(meshes.add(bevy::prelude::Rectangle::new(
                    TILE_SIZE as f32,
                    TILE_SIZE as f32,
                ))),
                MeshMaterial2d::<ColorMaterial>(materials.add(Color::srgb(0.2, 0.2, 0.2))),
            )),
            BlockType::Spikes => commands.spawn((
                Spikes,
                Position::new(vec2(x, y - 2.)),
                Mesh2d(meshes.add(bevy::prelude::Rectangle::new(TILE_SIZE as f32, 4.))),
                MeshMaterial2d::<ColorMaterial>(materials.add(Color::srgb(1., 0.2, 0.2))),
            )),
        };
    }
}

#[derive(Resource, Debug, Reflect, Clone, PartialEq, Eq, InspectorOptions)]
#[reflect(Resource, ReflectInspectorOptions)]
struct Room {
    blocks: Vec<BlockType>,
    /// The bottom left corner. Scale by 8 to get the position
    bottom_left: IVec2,
    /// The size of the room. Scale by 8 to get the position
    size: UVec2,
}
impl Room {
    pub fn new(width: u32, height: u32) -> Room {
        Room {
            blocks: vec![BlockType::Air; (height * width) as usize],
            bottom_left: ivec2(-2, -10),
            size: uvec2(width, height),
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

impl FromStr for Room {
    type Err = (usize, usize);

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let width = s.lines().map(|x| x.chars().count()).max().unwrap_or(1);
        let height = s.lines().count();
        let mut room = Room::new(width as u32, height as u32);
        for (y, line) in s.lines().enumerate() {
            let real_y = height - y - 1;
            for (x, char) in line.chars().enumerate() {
                room[uvec2(x as u32, real_y as u32)] = match char {
                    ' ' => BlockType::Air,
                    'x' => BlockType::Basic,
                    '^' => BlockType::Spikes,
                    _ => return Err((x, real_y)),
                }
            }
        }

        Ok(room)
    }
}

fn spawn(
    room: Res<Room>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let mut tiles = crate::physics::grid::Tiles::new(room.size);
    for pos in room.iter() {
        let block = room[pos];
        if block == BlockType::Basic {
            tiles.set((pos - room.bottom_left).as_uvec2(), true);
        }
        block.spawn(&mut commands, pos.x, pos.y, &mut meshes, &mut materials);
    }

    let center = (room.bottom_left.as_vec2() + room.size.as_vec2() / 2.) * 8.;
    commands.spawn((Collider::grid(center, tiles), SolidCollision));
}
