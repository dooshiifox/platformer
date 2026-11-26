pub mod player;
mod room;

use std::str::FromStr;

use crate::prelude::*;

pub const TILE_SIZE: u32 = 8;

pub struct LevelPlugin;
impl Plugin for LevelPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, room::spawn.after(crate::ui::setup_camera))
            .add_plugins(player::PlayerPlugin)
            .insert_resource(
                room::Room::from_str(include_str!("../../assets/level.room")).unwrap(),
            );
    }
}

component!(
    /// An interactible block in the world
    #[require(Name::new("Block"))]
    pub struct Block;
);
component!(
    /// Spikes that instantly kill the player.
    #[require(KillCollision, Collider::rectangle(TILE_SIZE as f32, 3.), Name::new("Spikes"))]
    pub struct Spikes;
);

#[derive(Resource, Debug, Reflect, Clone, PartialEq, Eq, Ord, PartialOrd, Default, Copy, Hash)]
pub enum BlockType {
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
                Position::new(vec2(x, y - 2.5)),
                SpriteOffset(vec2(0., 0.5)),
                Mesh2d(meshes.add(bevy::prelude::Rectangle::new(TILE_SIZE as f32, 3.))),
                MeshMaterial2d::<ColorMaterial>(materials.add(Color::srgb(1., 0.2, 0.2))),
            )),
        };
    }
}
