use std::fmt::Debug;

use bevy::asset::AsyncReadExt;

use crate::{
    level::{Level, LevelMetadata},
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

fn bytes_to_string(bytes: &[u8]) -> String {
    bytes.iter().map(|x| format!("{x:02X}")).join(" ")
}

pub enum ParserReader<'a> {
    Bytes(&'a [u8]),
    Async {
        buffer: Vec<u8>,
        reader: &'a mut dyn bevy::asset::io::Reader,
    },
}
impl<'a> Debug for ParserReader<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Bytes(arg0) => f.debug_tuple("Bytes").field(arg0).finish(),
            Self::Async { buffer, .. } => f
                .debug_struct("Async")
                .field("buffer", buffer)
                .finish_non_exhaustive(),
        }
    }
}

#[derive(Debug)]
pub struct Parser<'a> {
    index: usize,
    reader: ParserReader<'a>,
}
impl<'a> Parser<'a> {
    pub fn new_async(reader: &'a mut dyn bevy::asset::io::Reader) -> Self {
        Self {
            reader: ParserReader::Async {
                buffer: default(),
                reader,
            },
            index: 0,
        }
    }
    pub fn new_bytes(bytes: &'a [u8]) -> Self {
        Self {
            reader: ParserReader::Bytes(bytes),
            index: 0,
        }
    }

    pub fn buffer(&self) -> &[u8] {
        match &self.reader {
            ParserReader::Bytes(items) => items,
            ParserReader::Async { buffer, .. } => buffer,
        }
    }

    pub async fn read(&mut self, index: usize) -> Option<u8> {
        match &mut self.reader {
            ParserReader::Bytes(items) => items.get(index).cloned(),
            ParserReader::Async { buffer, reader } => {
                while index >= buffer.len() {
                    buffer.reserve(1024.max(index - buffer.len()));
                    // SAFETY: we're only writing to allocated memory and
                    // setting the len after
                    let read = unsafe {
                        let buf = buffer
                            .as_mut_ptr()
                            .add(buffer.len())
                            .cast_slice(buffer.capacity() - buffer.len())
                            .as_mut_unchecked();
                        reader.read(buf)
                    }
                    .await
                    .expect("couldnt read from file");

                    if read == 0 {
                        return None;
                    }

                    unsafe {
                        buffer.set_len(buffer.len() + read);
                    };
                }

                buffer.get(index).cloned()
            }
        }
    }

    pub fn known_remaining_bytes(&self) -> &[u8] {
        let buffer = self.buffer();
        if self.index >= buffer.len() {
            &[]
        } else {
            &buffer[self.index..]
        }
    }

    pub async fn remaining_bytes(&mut self) -> &[u8] {
        if let ParserReader::Async { buffer, reader } = &mut self.reader {
            reader
                .read_to_end(buffer)
                .await
                .expect("couldnt read level file");
        }

        self.known_remaining_bytes()
    }

    /// Reads until the predicate is fulfilled, returning a new parser instance
    /// with only the read bytes but the same offset so errors are correct.
    /// The byte approved by `until` will not be included, but will be skipped
    /// over in this parser. If the predicate is never fulfilled, this will
    /// return until the end of the bytes array.
    pub async fn get_until<'s>(&'s mut self, mut until: impl FnMut(u8) -> bool) -> Parser<'s> {
        let mut index = self.index;
        while let Some(byte) = self.read(index).await
            && !until(byte)
        {
            index += 1;
        }

        let start_index = self.index;
        self.index = index + 1;

        Parser {
            index: start_index,
            reader: ParserReader::Bytes(&self.buffer()[..self.index - 1]),
        }
    }

    pub async fn expect_bytes(&mut self, expected_bytes: &[u8]) -> Result<(), ExpectBytesError> {
        let end = self.index + expected_bytes.len();

        for (i, expected_byte) in expected_bytes.iter().cloned().enumerate() {
            let index = self.index + i;

            let Some(read) = self.read(index).await else {
                return Err(ExpectBytesError::NotEnoughBytes {
                    start: self.index,
                    expected_len: expected_bytes.len(),
                    actual_read: i,
                });
            };

            if read != expected_byte {
                return Err(ExpectBytesError::NotExpected {
                    start: self.index,
                    expected: bytes_to_string(expected_bytes),
                    actual: bytes_to_string(&self.buffer()[self.index..index]),
                });
            }
        }

        self.index = end;
        Ok(())
    }

    pub async fn parse_until_from_string<T: FromStr>(
        &mut self,
        until: impl FnMut(u8) -> bool,
    ) -> Result<T, ParseFromStringError<T>> {
        let start_index = self.index;
        let parser = self.get_until(until).await;
        info!(?parser);
        let remaining = parser.known_remaining_bytes();
        let end_index = start_index + remaining.len() - 1;

        let str = str::from_utf8(remaining).map_err(|error| ParseFromStringError::Utf8Error {
            start: start_index,
            end: end_index,
            error,
            bytes: bytes_to_string(remaining),
        })?;
        str.parse()
            .map_err(|error| ParseFromStringError::ParseError {
                ty: std::any::type_name::<T>(),
                start: start_index,
                end: end_index,
                error,
                bytes: bytes_to_string(remaining),
            })
    }
}

#[derive(thiserror::Error, PartialEq, Debug, Reflect)]
pub enum ExpectBytesError {
    #[error(
        "Expected to read {expected_len} bytes starting at byte {start} but could only read {actual_read}"
    )]
    NotEnoughBytes {
        start: usize,
        expected_len: usize,
        actual_read: usize,
    },

    #[error("Expected bytes `{expected}` starting at byte {start} but got `{actual}`")]
    NotExpected {
        start: usize,
        expected: String,
        actual: String,
    },
}

#[derive(thiserror::Error, PartialEq, Debug)]
pub enum ParseFromStringError<T: FromStr> {
    #[error(
        "Couldn't parse into a string between bytes {start}..={end}: {error}\nBytes: `{bytes}`"
    )]
    Utf8Error {
        start: usize,
        end: usize,
        error: std::str::Utf8Error,
        bytes: String,
    },

    #[error("Couldn't parse into {ty} between bytes {start}..={end}: {error}\nBytes: `{bytes}`")]
    ParseError {
        ty: &'static str,
        start: usize,
        end: usize,
        error: T::Err,
        bytes: String,
    },
}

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
            return Self::format_1_parse(parser).await;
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

    /// Parse the metadata from a level with level format version 1.
    async fn format_1_parse<'a>(parser: &mut Parser<'a>) -> Result<LevelMetadata, ParseLevelError> {
        let version = parser
            .parse_until_from_string::<semver::Version>(|b| b == b'\n')
            .await
            .map_err(ParseLevelError::Version)?;

        let id = parser
            .parse_until_from_string::<Identifier>(|b| b == b'\n')
            .await
            .map_err(ParseLevelError::Identifier)?;

        let author = parser
            .parse_until_from_string::<String>(|b| b == b'\n')
            .await
            .map_err(ParseLevelError::Author)?;
        if author.is_empty() {
            return Err(ParseLevelError::EmptyAuthor);
        }

        let name = parser
            .parse_until_from_string::<String>(|b| b == b'\n')
            .await
            .map_err(ParseLevelError::Name)?;
        if name.is_empty() {
            return Err(ParseLevelError::EmptyName);
        }

        Ok(LevelMetadata {
            format: 1,
            version: Version(version),
            id,
            author,
            name,
        })
    }
}

impl Level {
    pub fn from_bytes(bytes: &[u8]) -> Result<Level, ParseLevelError> {
        let mut parser = Parser::new_bytes(bytes);
        let future = std::pin::pin!(Self::from_parser(&mut parser));
        let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
        match Future::poll(future, &mut cx) {
            std::task::Poll::Ready(result) => result,
            std::task::Poll::Pending => panic!("Unexpected async work on bytes"),
        }
    }

    pub async fn from_reader(
        reader: &mut dyn bevy::asset::io::Reader,
    ) -> Result<Level, ParseLevelError> {
        let mut parser = Parser::new_async(reader);
        Self::from_parser(&mut parser).await
    }

    pub async fn from_parser<'a>(parser: &mut Parser<'a>) -> Result<Level, ParseLevelError> {
        let meta = LevelMetadata::from_parser(parser).await?;

        if meta.format == 1 {
            return Self::format_1_parse(parser, meta).await;
        }

        panic!(
            "so we could read the metadata for level format {} but not the actual file?",
            meta.format
        );
    }

    async fn format_1_parse<'a>(
        _parser: &mut Parser<'a>,
        meta: LevelMetadata,
    ) -> Result<Level, ParseLevelError> {
        Ok(Level {
            metadata: meta,
            rooms: HashMap::new(),
        })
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
    #[error("Couldn't parse level version: {0}")]
    Version(ParseFromStringError<semver::Version>),

    #[error("Couldn't parse level id: {0}")]
    Identifier(ParseFromStringError<Identifier>),

    #[error("Couldn't parse level author: {0}")]
    Author(ParseFromStringError<String>),
    #[error("Empty author field")]
    EmptyAuthor,

    #[error("Couldn't parse level name: {0}")]
    Name(ParseFromStringError<String>),
    #[error("Empty name field")]
    EmptyName,
}
