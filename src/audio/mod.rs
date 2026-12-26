pub mod parse;

use crate::prelude::*;

const MINIMUM_SUPPORTED_FORMAT: u32 = 1;
const LATEST_SUPPORTED_FORMAT: u32 = 1;

pub struct AudioPlugin;
impl Plugin for AudioPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(RegistryPlugin::<AudioList>::default())
            .init_asset::<AudioList>()
            .register_asset_loader(parse::AudioListLoader);
    }
}

#[derive(SystemParam)]
pub struct AudioRes<'w, 's> {
    commands: Commands<'w, 's>,
    registry: Res<'w, Registry<AudioList>>,
    asset_server: Res<'w, AssetServer>,
    audio: Res<'w, Assets<AudioList>>,
}
impl<'w, 's> AudioRes<'w, 's> {
    pub fn load_vanilla(&self, path: &'static str) -> Option<Handle<AudioList>> {
        self.registry
            .handle(&Identifier::const_vanilla(path), &self.asset_server)
    }

    pub fn play_sfx_on(
        &mut self,
        handle: impl Into<AssetId<AudioList>>,
        entity: Entity,
    ) -> Option<Entity> {
        let audio = self.audio.get(handle)?;
        audio.play_sfx_on(self.commands.reborrow(), entity)
    }

    pub fn play_sfx_at(
        &mut self,
        handle: impl Into<AssetId<AudioList>>,
        position: GlobalPosition,
    ) -> Option<Entity> {
        let audio = self.audio.get(handle)?;
        audio.play_sfx_at(self.commands.reborrow(), position)
    }
}

#[derive(Asset, Clone, Debug, PartialEq, Reflect)]
pub struct AudioList {
    meta: AudioListMeta,
    audio: Vec<AudioEntry>,
}
impl AudioList {
    pub fn random(&self) -> Option<&AudioEntry> {
        self.audio.choose(&mut rand::rng())
    }

    pub fn play_sfx_on(&self, mut commands: Commands, entity: Entity) -> Option<Entity> {
        let random_sound = self.random()?;
        let id = commands
            .spawn((
                Position::default(),
                AudioPlayer::new(random_sound.handle.clone()),
                random_sound.playback_settings(),
                PreferredVolume(random_sound.volume),
                ChildOf(entity),
            ))
            .id();
        Some(id)
    }

    pub fn play_sfx_at(&self, mut commands: Commands, position: GlobalPosition) -> Option<Entity> {
        let random_sound = self.random()?;
        let id = commands
            .spawn((
                position.into_position(),
                AudioPlayer::new(random_sound.handle.clone()),
                random_sound.playback_settings(),
                PreferredVolume(random_sound.volume),
            ))
            .id();
        Some(id)
    }
}

#[derive(Clone, Debug, PartialEq, Reflect)]
pub struct AudioEntry {
    handle: Handle<AudioSource>,
    volume: f32,
    loops: bool,
    extra: IdMap,
}
impl AudioEntry {
    pub fn playback_settings(&self) -> PlaybackSettings {
        PlaybackSettings {
            volume: bevy::audio::Volume::Linear(self.volume),
            mode: if self.loops {
                bevy::audio::PlaybackMode::Loop
            } else {
                bevy::audio::PlaybackMode::Despawn
            },
            spatial: true,
            ..default()
        }
    }
}

#[derive(Clone, Debug, PartialEq, Reflect)]
pub struct AudioListMeta {
    id: Identifier,
    extra: IdMap,
    format: u32,
}

#[derive(Component, Reflect, PartialEq, PartialOrd, Deref, DerefMut, Clone, Copy, Debug)]
pub struct PreferredVolume(pub f32);
impl Default for PreferredVolume {
    fn default() -> Self {
        Self(1.)
    }
}
