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
    #[require(StaticCollision, Collider::rectangle(TILE_SIZE as f32, TILE_SIZE as f32), Name::new("Block"))]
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
        let transform = Transform::from_xyz(
            (x * TILE_SIZE as i32) as f32,
            -((y * TILE_SIZE as i32) as f32),
            1.,
        );
        let position = Position::new(vec2(transform.translation.x, transform.translation.y));
        match self {
            BlockType::Air => return,
            BlockType::Basic => commands.spawn((
                Block,
                transform,
                position,
                Mesh2d(meshes.add(bevy::prelude::Rectangle::new(
                    TILE_SIZE as f32,
                    TILE_SIZE as f32,
                ))),
                MeshMaterial2d::<ColorMaterial>(materials.add(Color::srgb(0.2, 0.2, 0.2))),
            )),
            BlockType::Spikes => commands.spawn((
                Spikes,
                transform,
                position,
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
    width: u16,
    height: u16,
}
impl Room {
    pub fn new(width: u16, height: u16) -> Room {
        Room {
            blocks: vec![BlockType::Air; (height * width) as usize],
            width,
            height,
        }
    }

    pub fn get_index(&self, x: u16, y: u16) -> usize {
        y as usize * self.width as usize + x as usize
    }

    pub fn iter(&self) -> impl Iterator<Item = (u16, u16)> {
        (0..self.height).flat_map(|y| (0..self.width).map(move |x| (x, y)))
    }
}
impl Index<(u16, u16)> for Room {
    type Output = BlockType;

    fn index(&self, index: (u16, u16)) -> &Self::Output {
        &self.blocks[self.get_index(index.0, index.1)]
    }
}
impl IndexMut<(u16, u16)> for Room {
    fn index_mut(&mut self, index: (u16, u16)) -> &mut Self::Output {
        let index = self.get_index(index.0, index.1);
        &mut self.blocks[index]
    }
}

impl FromStr for Room {
    type Err = (usize, usize);

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let width = s.lines().map(|x| x.chars().count()).max().unwrap_or(1);
        let height = s.lines().count();
        let mut room = Room::new(width as u16, height as u16);
        for (y, line) in s.lines().enumerate() {
            for (x, char) in line.chars().enumerate() {
                room[(x as u16, y as u16)] = match char {
                    ' ' => BlockType::Air,
                    'x' => BlockType::Basic,
                    '^' => BlockType::Spikes,
                    _ => return Err((x, y)),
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
    for (x, y) in room.iter() {
        let block = room[(x, y)];
        block.spawn(
            &mut commands,
            x as i32,
            y as i32,
            &mut meshes,
            &mut materials,
        );
    }
}
