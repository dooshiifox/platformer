use super::*;
use crate::prelude::*;

impl RegistryItem for AudioList {
    type Meta = AudioListMeta;

    fn is_path_type(path: std::path::PathBuf) -> bool {
        path.extension().is_some_and(|ext| ext == "audiolist")
    }
}
impl AudioList {
    const FILE_ID: Identifier = Identifier::const_vanilla("file");
    const VOLUME_ID: Identifier = Identifier::const_vanilla("volume");
    const LOOP_ID: Identifier = Identifier::const_vanilla("loop");

    async fn from_parser(
        parser: &mut Parser<'_>,
        loader: &mut bevy::asset::LoadContext<'_>,
    ) -> Result<Self, ParseAudioListError> {
        let meta = AudioListMeta::from_parser(parser).await?;

        let data = parser
            .get_text::<Vec<IdMap>>()
            .await
            .map_err(ParseAudioListError::InvalidList)?;
        let mut audio = vec![];
        for mut entry in data {
            let filename = entry
                .take_str(&Self::FILE_ID)
                .map_err(ParseAudioListError::InvalidFilename)?;
            if filename.is_empty() {
                return Err(ParseAudioListError::EmptyFilename { map: entry });
            }
            let path = loader.path().path().with_file_name(filename.as_str());
            let handle = loader.load::<AudioSource>(path);

            let volume = match entry.take_f32(&Self::VOLUME_ID) {
                Ok(vol) => vol,
                Err(GetError::NotFound { .. }) => 1.,
                Err(e @ GetError::WrongType { .. }) => {
                    return Err(ParseAudioListError::InvalidVolume(e));
                }
            };

            let loops = match entry.take_bool(&Self::LOOP_ID) {
                Ok(loops) => loops,
                Err(GetError::NotFound { .. }) => false,
                Err(e @ GetError::WrongType { .. }) => {
                    return Err(ParseAudioListError::InvalidLoop(e));
                }
            };

            audio.push(AudioEntry {
                handle,
                volume,
                loops,
                extra: entry,
            })
        }

        Ok(AudioList { meta, audio })
    }
}
impl AudioListMeta {
    const HEADER: &[u8] = b"AUDIOLIST ";
    const ID_ID: Identifier = Identifier::const_vanilla("id");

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
        let mut map: IdMap = parser
            .get_text()
            .await
            .map_err(ParseAudioListError::Metadata)?;

        let id = map
            .take_id(&Self::ID_ID)
            .map_err(ParseAudioListError::Identifier1)?;

        Ok(Self {
            id,
            extra: map,
            format,
        })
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
    #[error("Couldn't parse the metadata of the audiolist: {0}")]
    Metadata(ReadValueError),
    #[error("Couldn't get the id of the audiolist: {0}")]
    Identifier1(GetError),

    ///
    /// DATA
    ///
    #[error(transparent)]
    InvalidList(ReadValueError),
    #[error("The file name was invalid: {0}")]
    InvalidFilename(GetError),
    #[error("The file name was empty in map: {map:?}")]
    EmptyFilename { map: IdMap },
    #[error("The volume was invalid: {0}")]
    InvalidVolume(GetError),
    #[error("The loop was invalid: {0}")]
    InvalidLoop(GetError),
}
