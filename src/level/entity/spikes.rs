use crate::{level::TILE_SIZE, prelude::*};

component!(
    /// Spikes that instantly kill the player.
    #[require(KillCollision, Collider::rectangle(TILE_SIZE as f32, 3.), Name::new("Spikes"))]
    pub struct Spikes;
);
impl Spikes {
    pub fn spawn(
        mut commands: Commands,
        x: i32,
        y: i32,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<ColorMaterial>,
    ) {
        let x = (x * TILE_SIZE as i32) as f32;
        let y = (y * TILE_SIZE as i32) as f32;

        commands.spawn((
            Spikes,
            Position::new(vec2(x, y - 2.5)),
            SpriteOffset(vec2(0., 0.5)),
            Mesh2d(meshes.add(bevy::prelude::Rectangle::new(TILE_SIZE as f32, 3.))),
            MeshMaterial2d::<ColorMaterial>(materials.add(Color::srgb(1., 0.2, 0.2))),
        ));
    }
}
