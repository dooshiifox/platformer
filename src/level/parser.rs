use crate::{level::Level, prelude::*};

const MINIMUM_SUPPORTED_FORMAT: u32 = 1;
const LATEST_SUPPORTED_FORMAT: u32 = 1;
const GAME_VERSION: &str = env!("CARGO_PKG_VERSION");

fn bytes_to_string(bytes: &[u8]) -> String {
    bytes.iter().map(|x| format!("{x:02X}")).join(" ")
}

struct Parser<'a> {
    index: usize,
    bytes: &'a [u8],
}
impl<'a> Parser<'a> {
    pub fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, index: 0 }
    }

    pub fn skip(&mut self, amount: usize) {
        self.index += amount;
    }

    pub fn remaining_bytes(&self) -> &[u8] {
        if self.index >= self.bytes.len() {
            &[]
        } else {
            &self.bytes[self.index..]
        }
    }

    /// Reads until the predicate is fulfilled, returning a new parser instance
    /// with only the read bytes but the same offset so errors are correct.
    /// The byte approved by `until` will not be included, but will be skipped
    /// over in this parser. If the predicate is never fulfilled, this will
    /// return until the end of the bytes array.
    pub fn get_until(&mut self, mut until: impl FnMut(u8) -> bool) -> Parser<'a> {
        let remaining = &self.bytes[self.index..];
        let end = remaining
            .iter()
            .find_position(|b| until(**b))
            .map(|x| self.index + x.0)
            .unwrap_or(self.bytes.len() - 1);

        let index = self.index;
        self.index = end + 1;

        Parser {
            index,
            bytes: &self.bytes[..end],
        }
    }

    pub fn expect_bytes(&mut self, expected_bytes: &[u8]) -> Result<(), ExpectBytesError> {
        let end = self.index + expected_bytes.len();
        if end > self.bytes.len() {
            return Err(ExpectBytesError::NotEnoughBytes {
                byte: self.index,
                expected_len: expected_bytes.len(),
                actual_read: self.bytes.len() - self.index,
            });
        }

        let b = &self.bytes[self.index..end];
        if b != expected_bytes {
            return Err(ExpectBytesError::NotExpected {
                byte: self.index,
                expected: bytes_to_string(expected_bytes),
                actual: bytes_to_string(b),
            });
        }

        self.index = end;

        Ok(())
    }

    pub fn parse_remaining_from_string<T: FromStr>(
        &mut self,
    ) -> Result<T, ParseFromStringError<T>> {
        let remaining = self.remaining_bytes();
        let str = str::from_utf8(remaining).map_err(|error| ParseFromStringError::Utf8Error {
            start: self.index,
            end: self.bytes.len() - 1,
            error,
            bytes: bytes_to_string(remaining),
        })?;
        str.parse()
            .map_err(|error| ParseFromStringError::ParseError {
                ty: std::any::type_name::<T>(),
                start: self.index,
                end: self.bytes.len() - 1,
                error,
                bytes: bytes_to_string(remaining),
            })
    }
}

#[derive(thiserror::Error, PartialEq, Debug, Reflect)]
pub enum ExpectBytesError {
    #[error(
        "Expected to read {expected_len} bytes at byte {byte} but could only read {actual_read}"
    )]
    NotEnoughBytes {
        byte: usize,
        expected_len: usize,
        actual_read: usize,
    },

    #[error("Expected bytes `{expected}` at byte {byte} but got `{actual}`")]
    NotExpected {
        byte: usize,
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

impl Level {
    pub fn from_bytes(bytes: &[u8]) -> Result<Level, ParseLevelError> {
        let mut parser = Parser::new(bytes);

        parser
            .expect_bytes(b"LEVEL ")
            .map_err(ParseLevelError::Header)?;

        let format = parser
            .get_until(|b| b == b'\n')
            .parse_remaining_from_string::<u32>()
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

        if format == 1 {
            return Self::parse_format_1(parser);
        }

        Err(ParseLevelError::UnsupportedFormat {
            got_format: format,
            last_supported_version: "[MISSING IF CASE]".into(),
        })
    }

    fn parse_format_1(mut parser: Parser) -> Result<Level, ParseLevelError> {
        let version = parser
            .get_until(|b| b == b'\n')
            .parse_remaining_from_string::<semver::Version>()
            .map_err(ParseLevelError::Version)?;

        let id = parser
            .get_until(|b| b == b'\n')
            .parse_remaining_from_string::<Identifier>()
            .map_err(ParseLevelError::Identifier)?;

        let author = parser
            .get_until(|b| b == b'\n')
            .parse_remaining_from_string::<String>()
            .map_err(ParseLevelError::Author)?;
        if author.is_empty() {
            return Err(ParseLevelError::EmptyAuthor);
        }

        let name = parser
            .get_until(|b| b == b'\n')
            .parse_remaining_from_string::<String>()
            .map_err(ParseLevelError::Name)?;
        if name.is_empty() {
            return Err(ParseLevelError::EmptyName);
        }

        Ok(Level {
            format: 1,
            version: Version(version),
            id,
            author,
            name,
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
