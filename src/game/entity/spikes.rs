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
    bundle: |In(args): In<SpawnArgs>, asset_server: Res<AssetServer>| {
        (
            Spikes,
            Sprite {
                image: asset_server.load("spikes.png"),
                color: args.tint(),
                ..default()
            },
            Collider::rectangle(TILE_SIZE_F, 3.).offset(vec2(0., -2.5)),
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
