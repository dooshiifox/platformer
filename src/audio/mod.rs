use bevy::asset::LoadedFolder;

use crate::prelude::*;

#[derive(SystemParam)]
pub struct AudioFolder<'w, 's> {
    commands: Commands<'w, 's>,
    folders: Res<'w, Assets<LoadedFolder>>,
    sounds: Res<'w, Assets<AudioSource>>,
}
impl<'w, 's> AudioFolder<'w, 's> {
    pub fn random(&self, folder: impl Into<AssetId<LoadedFolder>>) -> Option<Handle<AudioSource>> {
        let folder = self.folders.get(folder)?;
        let audio_sources = folder
            .handles
            .iter()
            .filter(|handle| {
                let handle = handle.id().typed_unchecked::<AudioSource>();
                self.sounds.contains(handle)
            })
            .collect_vec();
        audio_sources
            .choose(&mut rand::rng())
            .map(|x| ((*x).clone()).typed_unchecked())
    }

    pub fn play_sfx(
        &mut self,
        folder: impl Into<AssetId<LoadedFolder>>,
        entity: Entity,
        volume: f32,
    ) -> Option<Entity> {
        let random_sound = self.random(folder)?;
        let id = self
            .commands
            .entity(entity)
            .with_child((
                Position::default(),
                AudioPlayer::new(random_sound.clone()),
                PlaybackSettings {
                    volume: bevy::audio::Volume::Linear(volume),
                    mode: bevy::audio::PlaybackMode::Despawn,
                    spatial: true,
                    ..default()
                },
            ))
            .id();
        Some(id)
    }
}
