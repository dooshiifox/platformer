use crate::{level::TILE_SIZE, prelude::*};

component!(
    /// An interactible block in the world
    #[require(Name::new("Block"))]
    pub struct Block;
);

#[derive(Resource, Debug, Reflect, Clone, PartialEq, Eq, Ord, PartialOrd, Default, Copy, Hash)]
pub enum BlockType {
    #[default]
    Air,
    Basic,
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
        };
    }
}
