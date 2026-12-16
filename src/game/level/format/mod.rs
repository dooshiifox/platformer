mod format_1;
mod parse_value;
pub mod parser;

use std::fmt::Debug;

pub use parse_value::{IdMap, Value};

use crate::{
    game::level::{
        Level,
        format::{
            parse_value::GetError,
            parser::{ExpectBytesError, ParseFromStringError, Parser, ReadValueError},
        },
        metadata::LevelMetadata,
    },
    prelude::*,
};

// Read the metadata of all level files (files that end in .level)
// Store that in a resource (Levels)
//  Future: Subscribe to directory to watch for changes, additions, deletions, renames
//
// When level selected, change game state. Read the file as an asset. When the asset is finished
// loading, spawn all assets.

const MINIMUM_SUPPORTED_FORMAT: u32 = 1;
const LATEST_SUPPORTED_FORMAT: u32 = 1;
const GAME_VERSION: &str = env!("CARGO_PKG_VERSION");

impl LevelMetadata {
    /// Parse the metadata of a level file.
    pub async fn from_reader(
        reader: &mut dyn bevy::asset::io::Reader,
    ) -> Result<Self, ParseLevelError> {
        let mut parser = Parser::new_async(reader);
        Self::from_parser(&mut parser).await
    }

    /// Parse the metadata of a level file.
    pub async fn from_parser<'a>(parser: &mut Parser<'a>) -> Result<Self, ParseLevelError> {
        let format = Self::parse_header(parser).await?;

        if format == 1 {
            return format_1::parse_metadata(parser).await;
        }

        Err(ParseLevelError::UnsupportedFormat {
            got_format: format,
            last_supported_version: "[MISSING IF CASE]".into(),
        })
    }

    /// Parse the header of the level, returning the level format.
    ///
    /// The header is expected to be the string `LEVEL ` followed by a level
    /// format in plain ascii. The level format is a number indicating when
    /// this level was made and as such how to parse it.
    async fn parse_header<'a>(parser: &mut Parser<'a>) -> Result<u32, ParseLevelError> {
        parser
            .expect_bytes(b"LEVEL ")
            .await
            .map_err(ParseLevelError::Header)?;

        let format = parser
            .parse_until_from_string::<u32>(|b| b == b'\n')
            .await
            .map_err(ParseLevelError::Format)?;

        if format < MINIMUM_SUPPORTED_FORMAT {
            return Err(ParseLevelError::UnsupportedFormat {
                got_format: format,
                last_supported_version: match format {
                    // TODO: we need to make this more robust. we will forget.
                    0 => "[NEVER]".into(),
                    _ => "[UNKNOWN]".into(),
                },
            });
        }
        if format > LATEST_SUPPORTED_FORMAT {
            return Err(ParseLevelError::FutureFormat { got_format: format });
        }

        Ok(format)
    }

    fn write_header(&self, writer: &mut Vec<u8>) {
        writer.extend_from_slice(format!("LEVEL {}\n", self.format).as_bytes());

        if self.format == 1 {
            format_1::write_metadata(self, writer);
        }
    }
}

impl Level {
    // pub fn from_bytes(bytes: &[u8]) -> Result<Level, ParseLevelError> {
    //     let mut parser = Parser::new_bytes(bytes);
    //     let future = std::pin::pin!(Self::from_parser(&mut parser));
    //     let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
    //     match Future::poll(future, &mut cx) {
    //         std::task::Poll::Ready(result) => result,
    //         std::task::Poll::Pending => panic!("Unexpected async work on bytes"),
    //     }
    // }

    pub async fn from_reader(
        reader: &mut dyn bevy::asset::io::Reader,
    ) -> Result<Level, ParseLevelError> {
        let mut parser = Parser::new_async(reader);
        Self::from_parser(&mut parser).await
    }

    pub async fn from_parser<'a>(parser: &mut Parser<'a>) -> Result<Level, ParseLevelError> {
        let meta = LevelMetadata::from_parser(parser).await?;

        if meta.format == 1 {
            return format_1::parse_level(parser, meta).await;
        }

        panic!(
            "so we could read the metadata for level format {} but not the actual file?",
            meta.format
        );
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut vec = vec![];

        self.metadata.write_header(&mut vec);

        if self.metadata.format == 1 {
            format_1::write_level(self, &mut vec);
        }

        vec
    }
}

#[derive(thiserror::Error, Debug)]
pub enum ParseLevelError {
    ///
    /// HEADER ERRORS
    ///
    #[error("Couldn't parse level header: {0}")]
    Header(ExpectBytesError),

    ///
    /// LEVEL FORMAT ERRORS
    ///
    #[error("Couldn't parse level format: {0}")]
    Format(ParseFromStringError<u32>),
    #[error(
        "This format is not supported. The level format is v{got_format} but this was last supported in game version {last_supported_version}. The minimum supported level format is v{MINIMUM_SUPPORTED_FORMAT} (running {GAME_VERSION})"
    )]
    UnsupportedFormat {
        got_format: u32,
        last_supported_version: String,
    },
    #[error(
        "This format is not supported. The latest supported file format is v{LATEST_SUPPORTED_FORMAT} but got v{got_format}. Try update the game."
    )]
    FutureFormat { got_format: u32 },

    ///
    /// METADATA
    ///
    #[error("Couldn't parse level metadata map: {0}")]
    MetadataMap(ReadValueError),

    #[error(transparent)]
    Version(GetError),
    #[error("Couldn't parse level version `{version}`: {error}")]
    VersionCouldntParse {
        version: String,
        error: <semver::Version as FromStr>::Err,
    },

    #[error(transparent)]
    Identifier(GetError),

    #[error(transparent)]
    Author(GetError),
    #[error("Empty author field")]
    EmptyAuthor,

    #[error(transparent)]
    Name(GetError),
    #[error("Empty name field")]
    EmptyName,

    ///
    /// ROOM
    ///
    #[error(transparent)]
    RoomMap(ReadValueError),

    #[error(transparent)]
    RoomName(GetError),
    #[error("Empty room name")]
    EmptyRoomName,

    #[error(transparent)]
    RoomTiles(GetError),

    #[error(transparent)]
    RoomBlocks(GetError),

    #[error(transparent)]
    RoomPos(GetError),

    #[error(transparent)]
    RoomSize(GetError),

    #[error(transparent)]
    RoomEntitiesType(GetError),

    ///
    /// ROOM ENTITY
    ///
    #[error(transparent)]
    EntityIndex(GetError),

    #[error(transparent)]
    EntityType(GetError),

    #[error(transparent)]
    EntityPosition(GetError),
}
