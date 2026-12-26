use bevy::asset::AsyncReadExt;

use crate::prelude::*;
use std::fmt::Debug;

pub mod byte_read_write;
pub mod rle;
pub mod str_read_write;
pub mod value;

pub use byte_read_write::ByteReadWrite;
pub use rle::RunLengthEncoding;
pub use str_read_write::StrReadWrite;
pub use value::{GetError, IdMap, Value};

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
    pub index: usize,
    pub(super) reader: ParserReader<'a>,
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

    pub async fn read_at(&mut self, index: usize) -> Option<u8> {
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

    pub fn previous(&self) -> Option<u8> {
        self.buffer().get(self.index - 1).cloned()
    }
    pub async fn peek(&mut self) -> Result<u8, ReadValueError> {
        self.read_at(self.index)
            .await
            .ok_or(ReadValueError::NoByte {
                expected_index: self.index,
            })
    }
    pub async fn peek_many<const N: usize>(&mut self) -> Result<&[u8; N], ReadValueError> {
        // preloads up to the last byte we need.
        let start = self.index;
        let end = self.index + N - 1;
        if self.read_at(end).await.is_none() {
            return Err(ReadValueError::NoByte {
                expected_index: end,
            });
        }
        let bytes = self.buffer()[start..=end].as_array::<N>().unwrap();
        Ok(bytes)
    }

    pub async fn read(&mut self) -> Result<u8, ReadValueError> {
        let value = self.peek().await?;
        self.index += 1;
        Ok(value)
    }

    pub async fn peek_read(&mut self, consume_if: u8) -> Result<bool, ReadValueError> {
        let value = self.peek().await?;
        if value == consume_if {
            self.index += 1;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    pub async fn read_many<const N: usize>(&mut self) -> Result<&[u8; N], ReadValueError> {
        // TODO: merge this with peek_many. borrow checker wins again

        // preloads up to the last byte we need.
        let start = self.index;
        let end = self.index + N - 1;
        if self.read_at(end).await.is_none() {
            return Err(ReadValueError::NoByte {
                expected_index: end,
            });
        }
        self.index += N;
        let bytes = self.buffer()[start..=end].as_array::<N>().unwrap();
        Ok(bytes)
    }

    pub async fn has_more(&mut self) -> bool {
        self.read_at(self.index).await.is_some()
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

    pub async fn get<T: ByteReadWrite>(&mut self) -> Result<T, ReadValueError> {
        T::read_bytes(self).await
    }
    pub async fn get_text<T: StrReadWrite>(&mut self) -> Result<T, ReadValueError> {
        self.skip_whitespace().await;
        T::read_str(self).await
    }

    /// Skips all ascii whitespace, returning whether any whitespace was skipped.
    pub async fn skip_whitespace(&mut self) -> bool {
        let start_index = self.index;
        let mut index = self.index;
        while let Some(byte) = self.read_at(index).await
            && byte.is_ascii_whitespace()
        {
            index += 1;
        }

        self.index = index;

        // if the start index is the same as the end index, no whitespace was skipped
        start_index != self.index
    }

    /// Reads until the predicate is fulfilled, returning a new parser instance
    /// with only the read bytes but the same offset so errors are correct.
    /// The byte approved by `until` will not be included, but will be skipped
    /// over in this parser. If the predicate is never fulfilled, this will
    /// return until the end of the bytes array.
    pub async fn get_until<'s>(&'s mut self, mut until: impl FnMut(u8) -> bool) -> Parser<'s> {
        let mut index = self.index;
        while let Some(byte) = self.read_at(index).await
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

            let Some(read) = self.read_at(index).await else {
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

    pub async fn read_line<T: FromStr>(&mut self) -> Result<T, ParseFromStringError<T>> {
        self.parse_until_from_string(|c| c == b'\n').await
    }

    pub async fn read_empty_line(&mut self) -> Result<(), ParseEmptyLineError> {
        let start = self.index;
        match self.read_line::<String>().await {
            Ok(line) => line.is_empty().ok_or(ParseEmptyLineError::NotEmpty {
                start,
                end: start + line.len(),
                bytes: bytes_to_string(line.as_bytes()),
            }),
            Err(ParseFromStringError::Utf8Error {
                start,
                end,
                error,
                bytes,
            }) => Err(ParseEmptyLineError::Utf8Error {
                start,
                end,
                error,
                bytes,
            }),
        }
    }
}

#[derive(thiserror::Error, PartialEq, Debug, Clone)]
pub enum ReadValueError {
    #[error("Expected a byte at index {expected_index} but couldn't read one")]
    NoByte { expected_index: usize },

    #[error("Unknown type at {index}: `{got}`")]
    UnknownType { index: usize, got: String },

    #[error("Unexpected byte at index {index}: `{byte:x}`")]
    UnexpectedByte { index: usize, byte: u8 },

    #[error("Couldn't parse string: {0}")]
    InvalidString(#[from] ParseFromStringError<String>),

    #[error("Couldn't parse identifier: {0}")]
    InvalidIdentifier(#[from] ParseFromStringError<Identifier>),

    #[error(
        "Too much memory was asked to be allocated. Text may be being parsed as an amount. Index {index} / parsed as 0x{value:x}"
    )]
    OverAllocationBudget { index: usize, value: usize },

    #[error("Zero parsed in a non-zero value at {index}")]
    NonZeroZero { index: usize },

    #[error("Invalid boolean value at {index}")]
    InvalidBool { index: usize },

    #[error("Invalid digit at {index}: {error}")]
    InvalidDigit { index: usize, error: ReadDigitError },

    #[error("Expected whitespace as a separator at {index}")]
    ExpectedWhitespace { index: usize },

    #[error("String expected to start at {index} does not start with `\"`")]
    UnstartedString { index: usize },
    #[error("String starting at {index} does not end")]
    UnterminatedString { index: usize },

    #[error("Array expected to start at {index} does not start with `[`")]
    UnstartedArray { index: usize },
    #[error("Expected the array separator `;`: {0}")]
    InvalidArraySeparator(ExpectBytesError),

    #[error("Map expected to start at {index} does not start with `{{`")]
    UnstartedMap { index: usize },
    #[error("Expected the map key-value separator `=`: {0}")]
    InvalidMapKeySeparator(ExpectBytesError),
    #[error("Expected the map separator `;`: {0}")]
    InvalidMapSeparator(ExpectBytesError),
}

#[derive(thiserror::Error, PartialEq, Debug, Reflect, Clone)]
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

#[derive(thiserror::Error, PartialEq, Debug, Clone)]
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

#[derive(thiserror::Error, PartialEq, Debug, Clone)]
pub enum ParseEmptyLineError {
    #[error(
        "Couldn't parse into a string between bytes {start}..={end}: {error}\nBytes: `{bytes}`"
    )]
    Utf8Error {
        start: usize,
        end: usize,
        error: std::str::Utf8Error,
        bytes: String,
    },

    #[error(
        "Line between bytes {start}..={end} was not empty when it should be.\nBytes: `{bytes}`"
    )]
    NotEmpty {
        start: usize,
        end: usize,
        bytes: String,
    },
}

#[derive(thiserror::Error, PartialEq, Debug, Clone)]
pub enum ReadDigitError {
    #[error(
        "Couldn't parse into a string between bytes {start}..={end}: {error}\nBytes: `{bytes}`"
    )]
    Utf8Error {
        start: usize,
        end: usize,
        error: std::str::Utf8Error,
        bytes: String,
    },

    #[error(
        "Couldn't parse into an integer between bytes {start}..={end}: {error}\nDigits: `{digits}`"
    )]
    IntError {
        start: usize,
        end: usize,
        error: std::num::ParseIntError,
        digits: String,
    },

    #[error(
        "Couldn't parse into a float between bytes {start}..={end}: {error}\nDigits: `{digits}`"
    )]
    FloatError {
        start: usize,
        end: usize,
        error: std::num::ParseFloatError,
        digits: String,
    },

    #[error(
        "The provided integer was outside the range to fit in a {ty}. Expected {min}..={max}, got {got}"
    )]
    OutsideRange {
        ty: &'static str,
        min: String,
        max: String,
        got: String,
    },

    #[error("Expected an integer of type `{ty}` but got a float `{got}`")]
    UnexpectedFloat { ty: &'static str, got: String },
}
