use bevy::asset::LoadedFolder;

use crate::prelude::*;

/// A spot that the player can grapple onto
#[derive(Component, Reflect, Debug)]
#[require(Name::new("Grapple Spot"))]
pub struct DebugSoundEmitter {
    pub sounds: Handle<LoadedFolder>,
}

game_entity!(
    DebugSoundEmitter as "debug_sound_emitter",
    icon: |InRef(_attrs): InRef<IdMap>, asset_server: Res<AssetServer>| {
        ImageNode {
            image: asset_server.load("debug_sound_emitter.png"),
            ..default()
        }
    },
    bundle: |In(args): In<SpawnArgs>, asset_server: Res<AssetServer>| {
        (
            Sprite {
                image: asset_server.load("debug_sound_emitter.png"),
                color: args.tint(),
                ..default()
            },
                AudioPlayer::new(asset_server.load("audio/grapple/spot/1.wav"),),
                PlaybackSettings {
                    volume: bevy::audio::Volume::Linear(0.3),
                    mode: bevy::audio::PlaybackMode::Loop,
                    spatial: true,
                    ..default()
                },
        )
    },
    editor_entries: || {
        vec![
            EditorEntity {
                name: "Debug Sound Emitter".into(),
                attrs: default()
            }
        ]
    }
);
