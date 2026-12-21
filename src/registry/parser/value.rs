use std::{
    num::{NonZero, NonZeroU8},
    ops::Deref,
    sync::Arc,
};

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
                    expected_type: stringify!($pat).trim_start_matches("Value::"),
                    actual: value.clone(),
                }),
            })
    };

    (take $self:ident, $id:ident, $pat:pat => $expr:expr) => {
        $self
            .remove($id)
            .ok_or_else(|| GetError::NotFound {
                id: $id.clone(),
                map: $self.clone(),
            })
            .and_then(|value| match value {
                $pat => Ok($expr),
                _ => Err(GetError::WrongType {
                    id: $id.clone(),
                    expected_type: stringify!($pat).trim_start_matches("Value::"),
                    actual: value,
                }),
            })
    };
}

#[derive(Debug, PartialEq, Clone, Reflect, Default, Deref, DerefMut)]
pub struct IdMap(pub HashMap<Identifier, Value>);
impl IdMap {
    #[inline]
    pub fn get(&self, id: &Identifier) -> Option<&Value> {
        self.0.get(id)
    }

    #[inline]
    pub fn get_u64(&self, id: &Identifier) -> Result<u64, GetError> {
        get!(self, id, Value::U64(id) => *id)
    }

    #[inline]
    pub fn get_ivec2(&self, id: &Identifier) -> Result<IVec2, GetError> {
        get!(self, id, Value::IVec2(id) => *id)
    }
    #[inline]
    pub fn get_uvec2(&self, id: &Identifier) -> Result<UVec2, GetError> {
        get!(self, id, Value::UVec2(id) => *id)
    }

    #[inline]
    pub fn get_vec2(&self, id: &Identifier) -> Result<Vec2, GetError> {
        get!(self, id, Value::Vec2(id) => *id)
    }

    #[inline]
    pub fn get_str(&self, id: &Identifier) -> Result<Arc<str>, GetError> {
        get!(self, id, Value::String(str) => Arc::clone(str))
    }

    #[inline]
    pub fn take_str(&mut self, id: &Identifier) -> Result<Arc<str>, GetError> {
        get!(take self, id, Value::String(str) => str)
    }

    #[inline]
    pub fn get_id(&self, id: &Identifier) -> Result<Identifier, GetError> {
        get!(self, id, Value::Identifier(id) => id.clone())
    }

    #[inline]
    pub fn take_id(&mut self, id: &Identifier) -> Result<Identifier, GetError> {
        get!(take self, id, Value::Identifier(id) => id)
    }

    #[inline]
    pub fn take_u8id_map(
        &mut self,
        id: &Identifier,
    ) -> Result<HashMap<NonZeroU8, Identifier>, GetError> {
        get!(take self, id, Value::U8IdMap(map) => map)
    }

    #[inline]
    pub fn take_vec_id_map(&mut self, id: &Identifier) -> Result<Vec<IdMap>, GetError> {
        get!(take self, id, Value::VecIdMap(vecmap) => vecmap).map(|x| {
            // TODO: optimise this. Arc::try_unwrap and family dont work
            // because of unsized types.
            x.deref().into()
        })
    }

    #[inline]
    pub fn get_bytes(&self, id: &Identifier) -> Result<Arc<[u8]>, GetError> {
        self.get(id)
            .ok_or_else(|| GetError::NotFound {
                id: id.clone(),
                map: self.clone(),
            })
            .and_then(|value| match value {
                Value::Bytes(bytes) => Ok(Arc::clone(bytes)),
                Value::RleBytes(rle) => Ok(Arc::clone(&rle.0)),
                _ => Err(GetError::WrongType {
                    id: id.clone(),
                    expected_type: "Bytes or RleBytes",
                    actual: value.clone(),
                }),
            })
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
        actual: Value,
    },
}

#[derive(Debug, PartialEq, Clone, Reflect)]
pub enum Value {
    Bool(bool),
    I8(i8),
    U8(u8),
    I16(i16),
    U16(u16),
    I32(i32),
    U32(u32),
    I64(i64),
    U64(u64),
    IVec2(IVec2),
    UVec2(UVec2),
    F32(f32),
    F64(f64),
    Vec2(Vec2),
    String(Arc<str>),
    Identifier(Identifier),
    Vec(Arc<[Value]>),
    Bytes(Arc<[u8]>),
    Rle(RunLengthEncoding<Value>),
    RleBytes(RunLengthEncoding<u8>),
    VecIdMap(Arc<[IdMap]>),
    IdMap(IdMap),
    Map(HashMap<String, Value>),
    U8IdMap(HashMap<NonZeroU8, Identifier>),
}

#[derive(Debug, PartialEq, Clone, Reflect)]
pub struct RunLengthEncoding<T>(pub Arc<[T]>);

pub trait ByteReadWrite: Sized {
    async fn read<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError>;

    fn write(&self, writer: &mut Vec<u8>);
}

impl ByteReadWrite for Value {
    async fn read<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        let byte = parser.read().await?;

        match byte {
            // not sure what to do with 0x00 just yet.

            // INTS & BOOLS (0x01 - 0x0f)
            0x01 => bool::read(parser).await.map(Value::Bool),
            0x02 => i8::read(parser).await.map(Value::I8),
            0x03 => u8::read(parser).await.map(Value::U8),
            0x04 => i16::read(parser).await.map(Value::I16),
            0x05 => u16::read(parser).await.map(Value::U16),
            0x06 => i32::read(parser).await.map(Value::I32),
            0x07 => u32::read(parser).await.map(Value::U32),
            0x08 => i64::read(parser).await.map(Value::I64),
            0x09 => u64::read(parser).await.map(Value::U64),
            0x0a => IVec2::read(parser).await.map(Value::IVec2),
            0x0b => UVec2::read(parser).await.map(Value::UVec2),

            // FLOATS (0x10 - 0x1f)
            0x10 => f32::read(parser).await.map(Value::F32),
            0x11 => f64::read(parser).await.map(Value::F64),
            0x12 => Vec2::read(parser).await.map(Value::Vec2),

            // STRINGS (0x20 - 0x3f)
            0x20 => String::read(parser).await.map(|x| Value::String(x.into())),
            0x21 => Identifier::read(parser).await.map(Value::Identifier),

            // VECS (0x40 - 0x5f)
            0x40 => Box::pin(Vec::read(parser))
                .await
                .map(|x| Value::Vec(x.into())),
            0x41 => Vec::read(parser).await.map(|x| Value::Bytes(x.into())),
            0x42 => Box::pin(RunLengthEncoding::read(parser))
                .await
                .map(Value::Rle),
            0x43 => RunLengthEncoding::read(parser).await.map(Value::RleBytes),
            0x44 => Box::pin(Vec::read(parser))
                .await
                .map(|x| Value::VecIdMap(x.into())),

            // MAPS (0x60 - 0x7f)
            0x60 => Box::pin(IdMap::read(parser)).await.map(Value::IdMap),
            0x61 => Box::pin(HashMap::read(parser)).await.map(Value::Map),
            0x62 => Box::pin(HashMap::read(parser)).await.map(Value::U8IdMap),

            // INVALID
            _ => Err(ReadValueError::UnexpectedByte {
                index: parser.index,
                byte,
            }),
        }
    }

    fn write(&self, writer: &mut Vec<u8>) {
        match self {
            Value::Bool(val) => {
                writer.push(0x01);
                val.write(writer);
            }
            Value::I8(val) => {
                writer.push(0x02);
                val.write(writer);
            }
            Value::U8(val) => {
                writer.push(0x03);
                val.write(writer);
            }
            Value::I16(val) => {
                writer.push(0x04);
                val.write(writer);
            }
            Value::U16(val) => {
                writer.push(0x05);
                val.write(writer);
            }
            Value::I32(val) => {
                writer.push(0x06);
                val.write(writer);
            }
            Value::U32(val) => {
                writer.push(0x07);
                val.write(writer);
            }
            Value::I64(val) => {
                writer.push(0x08);
                val.write(writer);
            }
            Value::U64(val) => {
                writer.push(0x09);
                val.write(writer);
            }
            Value::IVec2(val) => {
                writer.push(0x0a);
                val.write(writer);
            }
            Value::UVec2(val) => {
                writer.push(0x0b);
                val.write(writer);
            }

            Value::F32(val) => {
                writer.push(0x10);
                val.write(writer);
            }
            Value::F64(val) => {
                writer.push(0x11);
                val.write(writer);
            }
            Value::Vec2(val) => {
                writer.push(0x12);
                val.write(writer);
            }

            Value::String(val) => {
                writer.push(0x20);
                val.deref().write(writer);
            }
            Value::Identifier(val) => {
                writer.push(0x21);
                val.write(writer);
            }

            Value::Vec(val) => {
                writer.push(0x40);
                val.deref().write(writer);
            }
            Value::Bytes(val) => {
                writer.push(0x41);
                val.deref().write(writer);
            }
            Value::Rle(val) => {
                writer.push(0x42);
                val.write(writer);
            }
            Value::RleBytes(val) => {
                writer.push(0x43);
                val.write(writer);
            }
            Value::VecIdMap(val) => {
                writer.push(0x44);
                val.deref().write(writer);
            }

            Value::IdMap(val) => {
                writer.push(0x60);
                val.write(writer);
            }
            Value::Map(val) => {
                writer.push(0x61);
                val.write(writer);
            }
            Value::U8IdMap(val) => {
                writer.push(0x62);
                val.write(writer);
            }
        }
    }
}

impl ByteReadWrite for bool {
    async fn read<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        parser.read().await.map(|x| x != 0)
    }

    fn write(&self, writer: &mut Vec<u8>) {
        writer.push(if *self { 1 } else { 0 });
    }
}
impl ByteReadWrite for i8 {
    async fn read<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        parser.read().await.map(|x| x.cast_signed())
    }

    fn write(&self, writer: &mut Vec<u8>) {
        writer.push(self.cast_unsigned());
    }
}
impl ByteReadWrite for u8 {
    async fn read<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        parser.read().await
    }

    fn write(&self, writer: &mut Vec<u8>) {
        writer.push(*self);
    }
}
impl ByteReadWrite for i16 {
    async fn read<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        parser.read_many().await.cloned().map(i16::from_be_bytes)
    }

    fn write(&self, writer: &mut Vec<u8>) {
        writer.extend_from_slice(&self.to_be_bytes());
    }
}
impl ByteReadWrite for u16 {
    async fn read<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        parser.read_many().await.cloned().map(u16::from_be_bytes)
    }

    fn write(&self, writer: &mut Vec<u8>) {
        writer.extend_from_slice(&self.to_be_bytes());
    }
}
impl ByteReadWrite for i32 {
    async fn read<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        parser.read_many().await.cloned().map(i32::from_be_bytes)
    }

    fn write(&self, writer: &mut Vec<u8>) {
        writer.extend_from_slice(&self.to_be_bytes());
    }
}
impl ByteReadWrite for u32 {
    async fn read<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        parser.read_many().await.cloned().map(u32::from_be_bytes)
    }

    fn write(&self, writer: &mut Vec<u8>) {
        writer.extend_from_slice(&self.to_be_bytes());
    }
}
impl ByteReadWrite for i64 {
    async fn read<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        parser.read_many().await.cloned().map(i64::from_be_bytes)
    }

    fn write(&self, writer: &mut Vec<u8>) {
        writer.extend_from_slice(&self.to_be_bytes());
    }
}
impl ByteReadWrite for u64 {
    async fn read<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        parser.read_many().await.cloned().map(u64::from_be_bytes)
    }

    fn write(&self, writer: &mut Vec<u8>) {
        writer.extend_from_slice(&self.to_be_bytes());
    }
}
impl<T> ByteReadWrite for NonZero<T>
where
    T: ByteReadWrite + std::num::ZeroablePrimitive,
{
    async fn read<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        let t: T = T::read(parser).await?;
        NonZero::new(t).ok_or(ReadValueError::NonZeroZero {
            index: parser.index,
        })
    }

    fn write(&self, writer: &mut Vec<u8>) {
        self.get().write(writer)
    }
}
impl ByteReadWrite for IVec2 {
    async fn read<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        let x = i32::read(parser).await?;
        let y = i32::read(parser).await?;
        Ok(IVec2::new(x, y))
    }

    fn write(&self, writer: &mut Vec<u8>) {
        self.x.write(writer);
        self.y.write(writer);
    }
}
impl ByteReadWrite for UVec2 {
    async fn read<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        let x = u32::read(parser).await?;
        let y = u32::read(parser).await?;
        Ok(UVec2::new(x, y))
    }

    fn write(&self, writer: &mut Vec<u8>) {
        self.x.write(writer);
        self.y.write(writer);
    }
}

impl ByteReadWrite for f32 {
    async fn read<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        parser.read_many().await.cloned().map(f32::from_be_bytes)
    }

    fn write(&self, writer: &mut Vec<u8>) {
        writer.extend_from_slice(&self.to_be_bytes());
    }
}
impl ByteReadWrite for f64 {
    async fn read<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        parser.read_many().await.cloned().map(f64::from_be_bytes)
    }

    fn write(&self, writer: &mut Vec<u8>) {
        writer.extend_from_slice(&self.to_be_bytes());
    }
}
impl ByteReadWrite for Vec2 {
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

impl ByteReadWrite for &str {
    async fn read<'a>(_parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        panic!("cant read a str: try read a String instead");
    }

    fn write(&self, writer: &mut Vec<u8>) {
        writer.extend_from_slice(self.as_bytes());
        writer.push(0);
    }
}
impl ByteReadWrite for String {
    async fn read<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        parser
            .parse_until_from_string(|b| b == 0)
            .await
            .map_err(|x| x.into())
    }

    fn write(&self, writer: &mut Vec<u8>) {
        self.as_str().write(writer);
    }
}
impl ByteReadWrite for Identifier {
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

impl<T: ByteReadWrite> ByteReadWrite for &[T] {
    async fn read<'a>(_parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        panic!("cant read a &[T]: try read a Vec<T> instead");
    }

    fn write(&self, writer: &mut Vec<u8>) {
        (self.len() as u32).write(writer);
        for item in self.iter() {
            item.write(writer);
        }
    }
}

impl<T: ByteReadWrite> ByteReadWrite for Vec<T> {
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
        self.as_slice().write(writer);
    }
}

impl<T: ByteReadWrite + Clone + PartialEq> ByteReadWrite for RunLengthEncoding<T> {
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

        Ok(RunLengthEncoding(vec.into()))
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

impl<K: ByteReadWrite + Eq + std::hash::Hash, V: ByteReadWrite> ByteReadWrite for HashMap<K, V> {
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
impl ByteReadWrite for IdMap {
    async fn read<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        HashMap::read(parser).await.map(Self)
    }

    fn write(&self, writer: &mut Vec<u8>) {
        self.0.write(writer);
    }
}
