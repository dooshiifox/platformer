use crate::prelude::*;

component!(
    /// Spikes that instantly kill the player.
    #[require(Name::new("Spikes"))]
    pub struct Spikes;
);

game_entity!(
    Spikes as "spikes",
    icon: |InRef(_attrs): InRef<IdMap>, asset_server: Res<AssetServer>| {
        ImageNode {
            image: asset_server.load("spikes.png"),
            ..default()
        }
    },
    bundle: |InRef(_attrs): InRef<IdMap>, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<ColorMaterial>>| {
        let mesh = meshes.add(bevy::prelude::Rectangle::new(TILE_SIZE_F, 3.));
        let material = materials.add(Color::srgb(1., 0.2, 0.2));

        (
            Spikes,
            Mesh2d(mesh),
            MeshMaterial2d(material),
            SpriteOffset(Position::new(vec2(0., -2.5))),
            Collider::rectangle(TILE_SIZE_F, 3.).offset(vec2(0., -2.)),
            KillCollision,
        )
    },
    editor_entries: || {
        vec![
            EditorEntity {
                name: "Spikes".into(),
                attrs: default()
            }
        ]
    }
);
