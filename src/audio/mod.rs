use crate::prelude::*;

const MINIMUM_SUPPORTED_FORMAT: u32 = 1;
const LATEST_SUPPORTED_FORMAT: u32 = 1;

pub struct AudioPlugin;
impl Plugin for AudioPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(RegistryPlugin::<AudioList>::default())
            .init_asset::<AudioList>()
            .register_asset_loader(AudioListLoader);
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
impl RegistryItem for AudioList {
    type Meta = AudioListMeta;

    fn is_path_type(path: std::path::PathBuf) -> bool {
        path.extension().is_some_and(|ext| ext == "audiolist")
    }
}
impl AudioList {
    pub fn random(&self) -> Option<&AudioEntry> {
        self.audio.choose(&mut rand::rng())
    }

    pub fn play_sfx_on(&self, mut commands: Commands, entity: Entity) -> Option<Entity> {
        let random_sound = self.random()?;
        let id = commands
            .entity(entity)
            .with_child((
                Position::default(),
                AudioPlayer::new(random_sound.handle.clone()),
                PlaybackSettings {
                    volume: bevy::audio::Volume::Linear(random_sound.volume),
                    mode: bevy::audio::PlaybackMode::Despawn,
                    spatial: true,
                    ..default()
                },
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
                PlaybackSettings {
                    volume: bevy::audio::Volume::Linear(random_sound.volume),
                    mode: bevy::audio::PlaybackMode::Despawn,
                    spatial: true,
                    ..default()
                },
            ))
            .id();
        Some(id)
    }

    async fn from_parser(
        parser: &mut Parser<'_>,
        loader: &mut bevy::asset::LoadContext<'_>,
    ) -> Result<Self, ParseAudioListError> {
        let meta = AudioListMeta::from_parser(parser).await?;

        let mut audio = vec![];
        while parser.has_more().await {
            parser
                .read_empty_line()
                .await
                .map_err(ParseAudioListError::ExpectedEmptyLine)?;

            let filename = parser
                .read_line()
                .await
                .map_err(ParseAudioListError::InvalidFilename)?;
            if filename.is_empty() {
                return Err(ParseAudioListError::EmptyFilename {
                    start: parser.index - 1,
                });
            }
            let path = loader.path().path().with_file_name(filename);
            let handle = loader.load::<AudioSource>(path);

            let volume = parser
                .read_line()
                .await
                .map_err(ParseAudioListError::InvalidVolume)?;

            audio.push(AudioEntry { handle, volume })
        }

        Ok(AudioList { meta, audio })
    }
}

#[derive(Clone, Debug, PartialEq, Reflect)]
pub struct AudioEntry {
    handle: Handle<AudioSource>,
    volume: f32,
}

#[derive(Clone, Debug, PartialEq, Reflect)]
pub struct AudioListMeta {
    id: Identifier,
    format: u32,
}
impl AudioListMeta {
    const HEADER: &[u8] = b"AUDIOLIST ";

    async fn from_parser(parser: &mut Parser<'_>) -> Result<Self, ParseAudioListError> {
        let format = Self::parse_header(parser).await?;

        if format == 1 {
            Self::parse_format_1(parser, format).await
        } else {
            unreachable!()
        }
    }

    async fn parse_header(parser: &mut Parser<'_>) -> Result<u32, ParseAudioListError> {
        parser
            .expect_bytes(Self::HEADER)
            .await
            .map_err(ParseAudioListError::Header)?;
        let format = parser
            .parse_until_from_string::<u32>(|b| b == b'\n')
            .await
            .map_err(ParseAudioListError::Format)?;

        if format < MINIMUM_SUPPORTED_FORMAT {
            return Err(ParseAudioListError::UnsupportedFormat {
                got_format: format,
                last_supported_version: match format {
                    // TODO: we need to make this more robust. we will forget.
                    0 => "[NEVER]".into(),
                    _ => "[UNKNOWN]".into(),
                },
            });
        }
        if format > LATEST_SUPPORTED_FORMAT {
            return Err(ParseAudioListError::FutureFormat { got_format: format });
        }

        Ok(format)
    }

    async fn parse_format_1(
        parser: &mut Parser<'_>,
        format: u32,
    ) -> Result<Self, ParseAudioListError> {
        let id = parser
            .read_line()
            .await
            .map_err(ParseAudioListError::Identifier1)?;

        Ok(Self { id, format })
    }
}
impl RegistryMeta for AudioListMeta {
    type Error = ParseAudioListError;

    async fn parse(reader: &mut dyn bevy::asset::io::Reader) -> Result<Self, Self::Error> {
        let mut parser = Parser::new_async(reader);
        Self::from_parser(&mut parser).await
    }

    fn get_id(&self) -> Identifier {
        self.id.clone()
    }
}

#[derive(Reflect, Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy, Default)]
pub struct AudioListLoader;
impl bevy::asset::AssetLoader for AudioListLoader {
    type Asset = AudioList;
    type Settings = ();
    type Error = ParseAudioListError;

    fn load(
        &self,
        reader: &mut dyn bevy::asset::io::Reader,
        _settings: &Self::Settings,
        load_context: &mut bevy::asset::LoadContext,
    ) -> impl bevy::tasks::ConditionalSendFuture<Output = Result<Self::Asset, Self::Error>> {
        Box::pin(async move {
            let mut parser = Parser::new_async(reader);
            AudioList::from_parser(&mut parser, load_context).await
        })
    }
}

#[derive(thiserror::Error, Debug)]
pub enum ParseAudioListError {
    #[error("Couldn't parse audiolist header: {0}")]
    Header(ExpectBytesError),

    #[error("Couldn't parse audiolist format: {0}")]
    Format(ParseFromStringError<u32>),

    #[error(
        "This format is not supported. The audiolist format is v{got_format} but this was last supported in game version {last_supported_version}. The minimum supported audiolist format is v{MINIMUM_SUPPORTED_FORMAT} (running {GAME_VERSION})"
    )]
    UnsupportedFormat {
        got_format: u32,
        last_supported_version: String,
    },
    #[error(
        "This format is not supported. The latest audiolist supported file format is v{LATEST_SUPPORTED_FORMAT} but got v{got_format}. Try update the game."
    )]
    FutureFormat { got_format: u32 },

    ///
    /// METADATA
    ///
    ///
    #[error(
        "Couldn't parse the identifier of the audiolist (this is expected to be on the second line): {0}"
    )]
    Identifier1(ParseFromStringError<Identifier>),

    ///
    /// DATA
    ///
    #[error("Expected an empty line to start the next audio entry: {0}")]
    ExpectedEmptyLine(ParseEmptyLineError),
    #[error("The file name was invalid: {0}")]
    InvalidFilename(ParseFromStringError<String>),
    #[error("The file name was empty around byte {start}")]
    EmptyFilename { start: usize },
    #[error("The volume was invalid: {0}")]
    InvalidVolume(ParseFromStringError<f32>),
}
