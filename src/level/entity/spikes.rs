use crate::{
    level::{TILE_SIZE, entity::GameEntity, format::IdMap},
    prelude::*,
};

component!(
    /// Spikes that instantly kill the player.
    #[require(KillCollision, Collider::rectangle(TILE_SIZE as f32, 3.), Name::new("Spikes"))]
    pub struct Spikes;
);
impl GameEntity for Spikes {
    fn id() -> Identifier {
        Identifier::const_vanilla("spikes")
    }

    fn spawn(world: &mut World, _pos: Vec2, _map: &IdMap) -> impl Bundle {
        let mut meshes = world.resource_mut::<Assets<Mesh>>();
        let mesh = meshes.add(bevy::prelude::Rectangle::new(TILE_SIZE as f32, 3.));

        let mut materials = world.resource_mut::<Assets<ColorMaterial>>();
        let material = materials.add(Color::srgb(1., 0.2, 0.2));

        (
            Spikes,
            // Position::new(pos + vec2(0., -2.5)),
            SpriteOffset(vec2(0., 0.5)),
            Mesh2d(mesh),
            MeshMaterial2d(material),
        )
    }

    fn encode() -> crate::level::format::IdMap {
        todo!()
    }
}
