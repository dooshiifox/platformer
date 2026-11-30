use super::parser::{Parser, ReadValueError};
use crate::prelude::*;

macro_rules! get {
    ($self:ident, $id:ident, $pat:pat => $expr:expr) => {
        $self
            .get($id)
            .ok_or_else(|| GetError::NotFound {
                id: $id.clone(),
                map: $self.clone(),
            })
            .and_then(|value| match value {
                $pat => Ok($expr),
                _ => Err(GetError::WrongType {
                    id: $id.clone(),
                    expected_type: stringify!($pat).trim_start_matches("ParsedValue::"),
                    actual: value.clone(),
                }),
            })
    };
}

#[derive(Debug, PartialEq, Clone, Reflect, Default, Deref, DerefMut)]
pub struct IdMap(pub HashMap<Identifier, ParsedValue>);
impl IdMap {
    #[inline]
    pub fn get(&self, id: &Identifier) -> Option<&ParsedValue> {
        self.0.get(id)
    }

    #[inline]
    pub fn get_str(&self, id: &Identifier) -> Result<&str, GetError> {
        get!(self, id, ParsedValue::String(str) => str.as_str())
    }

    #[inline]
    pub fn get_id(&self, id: &Identifier) -> Result<&Identifier, GetError> {
        get!(self, id, ParsedValue::Identifier(id) => id)
    }
}
#[derive(Debug, thiserror::Error, PartialEq, Clone)]
pub enum GetError {
    #[error("Expected a `{id}` key but couldn't find one: {map:?}")]
    NotFound { id: Identifier, map: IdMap },

    #[error("Expected the `{id}` key to be a {expected_type} but got {actual:?}")]
    WrongType {
        id: Identifier,
        expected_type: &'static str,
        actual: ParsedValue,
    },
}

#[derive(Debug, PartialEq, Clone, Reflect)]
pub enum ParsedValue {
    Bool(bool),
    I8(i8),
    U8(u8),
    I16(i16),
    U16(u16),
    I32(i32),
    U32(u32),
    I64(i64),
    U64(u64),
    F32(f32),
    F64(f64),
    Vec2(Vec2),
    String(String),
    Identifier(Identifier),
    Vec(Vec<ParsedValue>),
    Bytes(Vec<u8>),
    Rle(RunLengthEncoding<ParsedValue>),
    RleBytes(RunLengthEncoding<u8>),
    IdMap(IdMap),
    Map(HashMap<String, ParsedValue>),
}

#[derive(Debug, PartialEq, Clone, Reflect)]
pub struct RunLengthEncoding<T>(Vec<T>);

pub trait ParseValue: Sized {
    async fn read<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError>;

    fn write(&self, writer: &mut Vec<u8>);
}

impl ParseValue for ParsedValue {
    async fn read<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        let byte = parser.read().await?;

        match byte {
            // not sure what to do with 0x00 just yet.

            // INTS & BOOLS (0x01 - 0x0f)
            0x01 => bool::read(parser).await.map(ParsedValue::Bool),
            0x02 => i8::read(parser).await.map(ParsedValue::I8),
            0x03 => u8::read(parser).await.map(ParsedValue::U8),
            0x04 => i16::read(parser).await.map(ParsedValue::I16),
            0x05 => u16::read(parser).await.map(ParsedValue::U16),
            0x06 => i32::read(parser).await.map(ParsedValue::I32),
            0x07 => u32::read(parser).await.map(ParsedValue::U32),
            0x08 => i64::read(parser).await.map(ParsedValue::I64),
            0x09 => u64::read(parser).await.map(ParsedValue::U64),

            // FLOATS (0x10 - 0x1f)
            0x10 => f32::read(parser).await.map(ParsedValue::F32),
            0x11 => f64::read(parser).await.map(ParsedValue::F64),
            0x12 => Vec2::read(parser).await.map(ParsedValue::Vec2),

            // STRINGS (0x20 - 0x3f)
            0x20 => String::read(parser).await.map(ParsedValue::String),
            0x21 => Identifier::read(parser).await.map(ParsedValue::Identifier),

            // VECS (0x40 - 0x5f)
            0x40 => Box::pin(Vec::read(parser)).await.map(ParsedValue::Vec),
            0x41 => Vec::read(parser).await.map(ParsedValue::Bytes),
            0x42 => Box::pin(RunLengthEncoding::read(parser))
                .await
                .map(ParsedValue::Rle),
            0x43 => RunLengthEncoding::read(parser)
                .await
                .map(ParsedValue::RleBytes),

            // MAPS (0x60 - 0x7f)
            0x60 => Box::pin(IdMap::read(parser)).await.map(ParsedValue::IdMap),
            0x61 => Box::pin(HashMap::read(parser)).await.map(ParsedValue::Map),

            // INVALID
            _ => Err(ReadValueError::UnexpectedByte {
                index: parser.index,
                byte,
            }),
        }
    }

    fn write(&self, writer: &mut Vec<u8>) {
        match self {
            ParsedValue::Bool(val) => {
                writer.push(0x01);
                val.write(writer);
            }
            ParsedValue::I8(val) => {
                writer.push(0x02);
                val.write(writer);
            }
            ParsedValue::U8(val) => {
                writer.push(0x03);
                val.write(writer);
            }
            ParsedValue::I16(val) => {
                writer.push(0x04);
                val.write(writer);
            }
            ParsedValue::U16(val) => {
                writer.push(0x05);
                val.write(writer);
            }
            ParsedValue::I32(val) => {
                writer.push(0x06);
                val.write(writer);
            }
            ParsedValue::U32(val) => {
                writer.push(0x07);
                val.write(writer);
            }
            ParsedValue::I64(val) => {
                writer.push(0x08);
                val.write(writer);
            }
            ParsedValue::U64(val) => {
                writer.push(0x09);
                val.write(writer);
            }

            ParsedValue::F32(val) => {
                writer.push(0x10);
                val.write(writer);
            }
            ParsedValue::F64(val) => {
                writer.push(0x11);
                val.write(writer);
            }
            ParsedValue::Vec2(val) => {
                writer.push(0x12);
                val.write(writer);
            }

            ParsedValue::String(val) => {
                writer.push(0x20);
                val.write(writer);
            }
            ParsedValue::Identifier(val) => {
                writer.push(0x21);
                val.write(writer);
            }

            ParsedValue::Vec(val) => {
                writer.push(0x40);
                val.write(writer);
            }
            ParsedValue::Bytes(val) => {
                writer.push(0x41);
                val.write(writer);
            }
            ParsedValue::Rle(val) => {
                writer.push(0x42);
                val.write(writer);
            }
            ParsedValue::RleBytes(val) => {
                writer.push(0x43);
                val.write(writer);
            }

            ParsedValue::IdMap(val) => {
                writer.push(0x60);
                val.write(writer);
            }
            ParsedValue::Map(val) => {
                writer.push(0x61);
                val.write(writer);
            }
        }
    }
}

impl ParseValue for bool {
    async fn read<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        parser.read().await.map(|x| x != 0)
    }

    fn write(&self, writer: &mut Vec<u8>) {
        writer.push(if *self { 1 } else { 0 });
    }
}
impl ParseValue for i8 {
    async fn read<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        parser.read().await.map(|x| x.cast_signed())
    }

    fn write(&self, writer: &mut Vec<u8>) {
        writer.push(self.cast_unsigned());
    }
}
impl ParseValue for u8 {
    async fn read<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        parser.read().await
    }

    fn write(&self, writer: &mut Vec<u8>) {
        writer.push(*self);
    }
}
impl ParseValue for i16 {
    async fn read<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        parser.read_many().await.cloned().map(i16::from_be_bytes)
    }

    fn write(&self, writer: &mut Vec<u8>) {
        writer.extend_from_slice(&self.to_be_bytes());
    }
}
impl ParseValue for u16 {
    async fn read<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        parser.read_many().await.cloned().map(u16::from_be_bytes)
    }

    fn write(&self, writer: &mut Vec<u8>) {
        writer.extend_from_slice(&self.to_be_bytes());
    }
}
impl ParseValue for i32 {
    async fn read<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        parser.read_many().await.cloned().map(i32::from_be_bytes)
    }

    fn write(&self, writer: &mut Vec<u8>) {
        writer.extend_from_slice(&self.to_be_bytes());
    }
}
impl ParseValue for u32 {
    async fn read<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        parser.read_many().await.cloned().map(u32::from_be_bytes)
    }

    fn write(&self, writer: &mut Vec<u8>) {
        writer.extend_from_slice(&self.to_be_bytes());
    }
}
impl ParseValue for i64 {
    async fn read<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        parser.read_many().await.cloned().map(i64::from_be_bytes)
    }

    fn write(&self, writer: &mut Vec<u8>) {
        writer.extend_from_slice(&self.to_be_bytes());
    }
}
impl ParseValue for u64 {
    async fn read<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        parser.read_many().await.cloned().map(u64::from_be_bytes)
    }

    fn write(&self, writer: &mut Vec<u8>) {
        writer.extend_from_slice(&self.to_be_bytes());
    }
}
impl ParseValue for f32 {
    async fn read<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        parser.read_many().await.cloned().map(f32::from_be_bytes)
    }

    fn write(&self, writer: &mut Vec<u8>) {
        writer.extend_from_slice(&self.to_be_bytes());
    }
}
impl ParseValue for f64 {
    async fn read<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        parser.read_many().await.cloned().map(f64::from_be_bytes)
    }

    fn write(&self, writer: &mut Vec<u8>) {
        writer.extend_from_slice(&self.to_be_bytes());
    }
}
impl ParseValue for Vec2 {
    async fn read<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        let x = f32::read(parser).await?;
        let y = f32::read(parser).await?;
        Ok(Vec2::new(x, y))
    }

    fn write(&self, writer: &mut Vec<u8>) {
        self.x.write(writer);
        self.y.write(writer);
    }
}

impl ParseValue for String {
    async fn read<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        parser
            .parse_until_from_string(|b| b == 0)
            .await
            .map_err(|x| x.into())
    }

    fn write(&self, writer: &mut Vec<u8>) {
        writer.extend_from_slice(self.as_bytes());
        writer.push(0);
    }
}
impl ParseValue for Identifier {
    async fn read<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        parser
            .parse_until_from_string(|b| b == 0)
            .await
            .map_err(|x| x.into())
    }

    fn write(&self, writer: &mut Vec<u8>) {
        self.to_string().write(writer);
    }
}

impl<T: ParseValue> ParseValue for Vec<T> {
    async fn read<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        let len = u32::read(parser).await?;
        // if a vec requires over 4 megabytes i think something is wrong
        if len as usize * size_of::<T>() > 4_000_000 {
            return Err(ReadValueError::OverAllocationBudget {
                index: parser.index,
                value: len as usize,
            });
        }

        let mut vec = Vec::with_capacity(len as usize);
        for _ in 0..len {
            let value = T::read(parser).await?;
            vec.push(value);
        }

        Ok(vec)
    }

    fn write(&self, writer: &mut Vec<u8>) {
        (self.len() as u32).write(writer);
        for item in self.iter() {
            item.write(writer);
        }
    }
}

impl<T: ParseValue + Clone + PartialEq> ParseValue for RunLengthEncoding<T> {
    async fn read<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        let len = u32::read(parser).await?;
        // if a vec requires over 4 megabytes i think something is wrong
        if len as usize * size_of::<T>() > 4_000_000 {
            return Err(ReadValueError::OverAllocationBudget {
                index: parser.index,
                value: len as usize,
            });
        }

        // encoded as length and then the item
        // if the length is 0 then exit
        let mut vec = Vec::with_capacity(len as usize);
        let mut count;
        while {
            count = parser.read().await?;
            count != 0
        } {
            let value = T::read(parser).await?;
            for _ in 0..count {
                vec.push(value.clone());
            }
        }

        Ok(RunLengthEncoding(vec))
    }

    fn write(&self, writer: &mut Vec<u8>) {
        // encode as length and then the item
        // if the length is 0 then exit
        (self.0.len() as u32).write(writer);

        let mut index = 0;
        while index < self.0.len() {
            let current = &self.0[index];
            let start = index;
            while {
                index += 1;
                index < self.0.len() && current == &self.0[index]
            } {}

            let mut len = index - start;
            while len > 0xff {
                u8::write(&0xff, writer);
                current.write(writer);
                len -= 0xff;
            }
            u8::write(&(len as u8), writer);
            current.write(writer);
        }

        u8::write(&0, writer);
    }
}

impl<K: ParseValue + Eq + std::hash::Hash, V: ParseValue> ParseValue for HashMap<K, V> {
    async fn read<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        let len = u32::read(parser).await?;
        // if a hashmap requires over half a megabyte i think something is wrong
        if len as usize * size_of::<V>() > 500_000 {
            return Err(ReadValueError::OverAllocationBudget {
                index: parser.index,
                value: len as usize,
            });
        }

        let mut map = HashMap::with_capacity(len as usize);
        for _ in 0..len {
            let key = K::read(parser).await?;
            let value = V::read(parser).await?;
            map.insert(key, value);
        }

        Ok(map)
    }

    fn write(&self, writer: &mut Vec<u8>) {
        (self.len() as u32).write(writer);
        for (key, value) in self.iter() {
            key.write(writer);
            value.write(writer);
        }
    }
}
impl ParseValue for IdMap {
    async fn read<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        HashMap::read(parser).await.map(Self)
    }

    fn write(&self, writer: &mut Vec<u8>) {
        self.0.write(writer);
    }
}
