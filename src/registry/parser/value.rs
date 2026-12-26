use std::{num::NonZeroU8, ops::Deref, sync::Arc};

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
    pub fn take_bool(&mut self, id: &Identifier) -> Result<bool, GetError> {
        get!(take self, id, Value::Bool(b) => b)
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
    pub fn take_f32(&mut self, id: &Identifier) -> Result<f32, GetError> {
        get!(take self, id, Value::F32(v) => v)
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
impl byte_read_write::ByteReadWrite for IdMap {
    async fn read_bytes<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        HashMap::read_bytes(parser).await.map(Self)
    }

    fn write_bytes(&self, writer: &mut Vec<u8>) {
        self.0.write_bytes(writer);
    }
}
impl str_read_write::StrReadWrite for IdMap {
    async fn read_str<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        HashMap::read_str(parser).await.map(Self)
    }

    fn write_str(&self, writer: &mut str_read_write::IndentWriter) {
        self.0.write_str(writer);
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

/// ARRAY<ty, value>: #[<ty>] [<<value>;+><;?>]
/// MAP<ty, key, value>:  #{<ty>} { <<<key> = <value>>;+> <;?> }
///
/// BOOL:     #true|#false
/// INT:      #<i8|u8|i16|u16|i32|u32|i64|u64> <num>
/// FLOAT:    #<f32|f64> <num>
/// VEC:      #<ivec2|uvec2|vec2> <num> <num>
/// STR:      "<string>"
/// IDENT:    <ident>:<ident> OR :<ident>
/// VEC:      ARRAY<?, value>
/// BYTES:    ARRAY<u8, num>
/// VECIDMAP: ARRAY<idmap, IDMAP>
/// IDMAP:    MAP<id, IDENT, value>
/// MAP:      MAP<map, STR, value>
/// U8IDMAP:  MAP<u8id, num, IDENT>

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

impl super::byte_read_write::ByteReadWrite for Value {
    async fn read_bytes<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        let byte = parser.read().await?;

        match byte {
            // not sure what to do with 0x00 just yet.

            // INTS & BOOLS (0x01 - 0x0f)
            0x01 => bool::read_bytes(parser).await.map(Value::Bool),
            0x02 => i8::read_bytes(parser).await.map(Value::I8),
            0x03 => u8::read_bytes(parser).await.map(Value::U8),
            0x04 => i16::read_bytes(parser).await.map(Value::I16),
            0x05 => u16::read_bytes(parser).await.map(Value::U16),
            0x06 => i32::read_bytes(parser).await.map(Value::I32),
            0x07 => u32::read_bytes(parser).await.map(Value::U32),
            0x08 => i64::read_bytes(parser).await.map(Value::I64),
            0x09 => u64::read_bytes(parser).await.map(Value::U64),
            0x0a => IVec2::read_bytes(parser).await.map(Value::IVec2),
            0x0b => UVec2::read_bytes(parser).await.map(Value::UVec2),

            // FLOATS (0x10 - 0x1f)
            0x10 => f32::read_bytes(parser).await.map(Value::F32),
            0x11 => f64::read_bytes(parser).await.map(Value::F64),
            0x12 => Vec2::read_bytes(parser).await.map(Value::Vec2),

            // STRINGS (0x20 - 0x3f)
            0x20 => String::read_bytes(parser)
                .await
                .map(|x| Value::String(x.into())),
            0x21 => Identifier::read_bytes(parser).await.map(Value::Identifier),

            // VECS (0x40 - 0x5f)
            0x40 => Box::pin(Vec::read_bytes(parser))
                .await
                .map(|x| Value::Vec(x.into())),
            0x41 => Vec::read_bytes(parser)
                .await
                .map(|x| Value::Bytes(x.into())),
            0x42 => Box::pin(RunLengthEncoding::read_bytes(parser))
                .await
                .map(Value::Rle),
            0x43 => RunLengthEncoding::read_bytes(parser)
                .await
                .map(Value::RleBytes),
            0x44 => Box::pin(Vec::read_bytes(parser))
                .await
                .map(|x| Value::VecIdMap(x.into())),

            // MAPS (0x60 - 0x7f)
            0x60 => Box::pin(IdMap::read_bytes(parser)).await.map(Value::IdMap),
            0x61 => Box::pin(HashMap::read_bytes(parser)).await.map(Value::Map),
            0x62 => Box::pin(HashMap::read_bytes(parser))
                .await
                .map(Value::U8IdMap),

            // INVALID
            _ => Err(ReadValueError::UnexpectedByte {
                index: parser.index,
                byte,
            }),
        }
    }

    fn write_bytes(&self, writer: &mut Vec<u8>) {
        match self {
            Value::Bool(val) => {
                writer.push(0x01);
                val.write_bytes(writer);
            }
            Value::I8(val) => {
                writer.push(0x02);
                val.write_bytes(writer);
            }
            Value::U8(val) => {
                writer.push(0x03);
                val.write_bytes(writer);
            }
            Value::I16(val) => {
                writer.push(0x04);
                val.write_bytes(writer);
            }
            Value::U16(val) => {
                writer.push(0x05);
                val.write_bytes(writer);
            }
            Value::I32(val) => {
                writer.push(0x06);
                val.write_bytes(writer);
            }
            Value::U32(val) => {
                writer.push(0x07);
                val.write_bytes(writer);
            }
            Value::I64(val) => {
                writer.push(0x08);
                val.write_bytes(writer);
            }
            Value::U64(val) => {
                writer.push(0x09);
                val.write_bytes(writer);
            }
            Value::IVec2(val) => {
                writer.push(0x0a);
                val.write_bytes(writer);
            }
            Value::UVec2(val) => {
                writer.push(0x0b);
                val.write_bytes(writer);
            }

            Value::F32(val) => {
                writer.push(0x10);
                val.write_bytes(writer);
            }
            Value::F64(val) => {
                writer.push(0x11);
                val.write_bytes(writer);
            }
            Value::Vec2(val) => {
                writer.push(0x12);
                val.write_bytes(writer);
            }

            Value::String(val) => {
                writer.push(0x20);
                val.deref().write_bytes(writer);
            }
            Value::Identifier(val) => {
                writer.push(0x21);
                val.write_bytes(writer);
            }

            Value::Vec(val) => {
                writer.push(0x40);
                val.deref().write_bytes(writer);
            }
            Value::Bytes(val) => {
                writer.push(0x41);
                val.deref().write_bytes(writer);
            }
            Value::Rle(val) => {
                writer.push(0x42);
                val.write_bytes(writer);
            }
            Value::RleBytes(val) => {
                writer.push(0x43);
                val.write_bytes(writer);
            }
            Value::VecIdMap(val) => {
                writer.push(0x44);
                val.deref().write_bytes(writer);
            }

            Value::IdMap(val) => {
                writer.push(0x60);
                val.write_bytes(writer);
            }
            Value::Map(val) => {
                writer.push(0x61);
                val.write_bytes(writer);
            }
            Value::U8IdMap(val) => {
                writer.push(0x62);
                val.write_bytes(writer);
            }
        }
    }
}

impl str_read_write::StrReadWrite for Value {
    async fn read_str<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        parser.skip_whitespace().await;
        match parser.peek().await? {
            b'"' => String::read_str(parser)
                .await
                .map(|x| Self::String(x.into())),
            b'#' => {
                // skip over the #
                parser.read().await?;
                let ty: String = parser
                    .parse_until_from_string(|u| u.is_ascii_whitespace())
                    .await?;
                parser.skip_whitespace().await;
                match ty.to_lowercase().as_str() {
                    // INTS
                    "i8" => i8::read_str(parser).await.map(Self::I8),
                    "u8" => u8::read_str(parser).await.map(Self::U8),
                    "i16" => i16::read_str(parser).await.map(Self::I16),
                    "u16" => u16::read_str(parser).await.map(Self::U16),
                    "i32" => i32::read_str(parser).await.map(Self::I32),
                    "u32" => u32::read_str(parser).await.map(Self::U32),
                    "i64" => i64::read_str(parser).await.map(Self::I64),
                    "u64" => u64::read_str(parser).await.map(Self::U64),
                    "ivec2" => IVec2::read_str(parser).await.map(Self::IVec2),
                    "uvec2" => UVec2::read_str(parser).await.map(Self::UVec2),

                    // FLOATS
                    "f32" => f32::read_str(parser).await.map(Self::F32),
                    "f64" => f64::read_str(parser).await.map(Self::F64),
                    "vec2" => Vec2::read_str(parser).await.map(Self::Vec2),

                    // VECS
                    "[?]" => Box::pin(Vec::read_str(parser))
                        .await
                        .map(|x| Self::Vec(x.into())),
                    "[u8]" => Box::pin(Vec::read_str(parser))
                        .await
                        .map(|x| Self::Bytes(x.into())),
                    "[{id}]" => Box::pin(Vec::read_str(parser))
                        .await
                        .map(|x| Self::VecIdMap(x.into())),

                    // MAPS
                    "{id}" => Box::pin(IdMap::read_str(parser)).await.map(Self::IdMap),
                    "{?}" => Box::pin(HashMap::read_str(parser)).await.map(Self::Map),
                    "{u8,id}" => Box::pin(HashMap::read_str(parser)).await.map(Self::U8IdMap),

                    _ => Err(ReadValueError::UnknownType {
                        index: parser.index,
                        got: ty,
                    }),
                }
            }
            // "true"
            b't' if let Ok(next) = parser.peek_many::<5>().await
                && matches!(next, [b't', b'r', b'u', b'e', _])
                && !(next[4].is_ascii_alphanumeric() || next[4] == b'_') =>
            {
                // consume the "true" but not the next character
                parser.index += 4;
                Ok(Self::Bool(true))
            }
            // "false"
            b'f' if let Ok(next) = parser.peek_many::<6>().await
                && matches!(next, [b'f', b'a', b'l', b's', b'e', _])
                && !(next[5].is_ascii_alphanumeric() || next[5] == b'_') =>
            {
                // consume the "false" but not the next character
                parser.index += 5;
                Ok(Self::Bool(false))
            }

            // Identifier
            b if char::from_u32(b as u32).is_some_and(Identifier::is_valid_starting_char) => {
                Identifier::read_str(parser).await.map(Value::Identifier)
            }

            // Unknown
            byte => Err(ReadValueError::UnexpectedByte {
                index: parser.index,
                byte,
            }),
        }
    }

    fn write_str(&self, writer: &mut str_read_write::IndentWriter) {
        match self {
            Value::Bool(b) => b.write_str(writer),
            Value::I8(v) => {
                writer.append("#i8 ");
                v.write_str(writer);
            }
            Value::U8(v) => {
                writer.append("#u8 ");
                v.write_str(writer);
            }
            Value::I16(v) => {
                writer.append("#i16 ");
                v.write_str(writer);
            }
            Value::U16(v) => {
                writer.append("#u16 ");
                v.write_str(writer);
            }
            Value::I32(v) => {
                writer.append("#i32 ");
                v.write_str(writer);
            }
            Value::U32(v) => {
                writer.append("#u32 ");
                v.write_str(writer);
            }
            Value::I64(v) => {
                writer.append("#i64 ");
                v.write_str(writer);
            }
            Value::U64(v) => {
                writer.append("#u64 ");
                v.write_str(writer);
            }
            Value::IVec2(v) => {
                writer.append("#ivec2 ");
                v.write_str(writer);
            }
            Value::UVec2(v) => {
                writer.append("#uvec2 ");
                v.write_str(writer);
            }
            Value::F32(v) => {
                writer.append("#f32 ");
                v.write_str(writer);
            }
            Value::F64(v) => {
                writer.append("#f64 ");
                v.write_str(writer);
            }
            Value::Vec2(v) => {
                writer.append("#vec2 ");
                v.write_str(writer);
            }
            Value::String(v) => v.deref().write_str(writer),
            Value::Identifier(v) => v.write_str(writer),
            Value::Vec(v) => {
                writer.append("#[?] ");
                v.deref().write_str(writer);
            }
            Value::Bytes(v) => {
                writer.append("#[u8] ");
                v.deref().write_str(writer);
            }
            Value::Rle(v) => {
                writer.append("#[?] ");
                v.write_str(writer);
            }
            Value::RleBytes(v) => {
                writer.append("#[u8] ");
                v.write_str(writer);
            }
            Value::VecIdMap(v) => {
                writer.append("#[{id}] ");
                v.deref().write_str(writer);
            }
            Value::IdMap(v) => {
                writer.append("#{id} ");
                v.write_str(writer);
            }
            Value::Map(v) => {
                writer.append("#{?} ");
                v.write_str(writer);
            }
            Value::U8IdMap(v) => {
                writer.append("#{u8,id} ");
                v.write_str(writer);
            }
        }
    }
}
