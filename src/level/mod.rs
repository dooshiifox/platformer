mod player;

use std::{
    ops::{Index, IndexMut},
    str::FromStr,
};

use crate::prelude::*;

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
    #[require(RigidBody::Static, Collider::rectangle(1., 1.))]
    pub struct Block;
);

#[derive(Resource, Debug, Reflect, Clone, PartialEq, Eq, Ord, PartialOrd, Default, Copy, Hash)]
enum BlockType {
    #[default]
    Air,
    Basic,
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
        if block == BlockType::Air {
            continue;
        }

        commands.spawn((
            Block,
            Transform::from_xyz(x as f32, -(y as f32), 1.),
            Mesh2d(meshes.add(Rectangle::new(1., 1.))),
            MeshMaterial2d::<ColorMaterial>(materials.add(Color::srgb(0.2, 0.2, 0.2))),
        ));
    }
}
