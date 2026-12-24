use crate::prelude::*;

/// A spot that the player can grapple onto
#[derive(Component, Reflect, Debug)]
#[require(Name::new("Grapple Spot"))]
pub struct GrappleSpot {
    pub sounds: Option<Handle<AudioList>>,
}

game_entity!(
    GrappleSpot as "grapple_spot",
    icon: |InRef(_attrs): InRef<IdMap>, asset_server: Res<AssetServer>| {
        ImageNode {
            image: asset_server.load("grapple_spot.png"),
            ..default()
        }
    },
    bundle: |In(args): In<SpawnArgs>, audio: AudioRes, asset_server: Res<AssetServer>| {
        (
            GrappleSpot {
                sounds: audio.load_vanilla("grapple.spot.attach")
            },
            Sprite {
                image: asset_server.load("grapple_spot.png"),
                color: args.tint(),
                ..default()
            },
            Collider::point(vec2(0., 3.))
        )
    },
    editor_entries: || {
        vec![
            EditorEntity {
                name: "Grapple Spot".into(),
                attrs: default()
            }
        ]
    }
);
