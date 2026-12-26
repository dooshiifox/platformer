use crate::{prelude::*, registry::parser::bytes_to_string};

pub struct IndentWriter {
    pub indent: usize,
    pub str: String,
}
impl IndentWriter {
    pub fn append(&mut self, str: &str) {
        self.str.push_str(str);
    }

    pub fn newline(&mut self) {
        self.append(&"\t".repeat(self.indent));
    }

    pub fn indent(&mut self) {
        self.indent += 1;
    }

    pub fn unindent(&mut self) {
        self.indent -= 1;
    }
}

pub trait StrReadWrite: Sized {
    async fn read_str<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError>;

    fn write_str(&self, writer: &mut IndentWriter);
}

pub enum Digit {
    Int(i128),
    Float(f64),
}

async fn read_digit(parser: &mut Parser<'_>) -> Result<Digit, ReadDigitError> {
    let start_index = parser.index;
    let subparser = parser
        .get_until(|c| !matches!(c, b'-' | b'.' | b'_' | b'0'..=b'9'))
        .await;
    let remaining = subparser.known_remaining_bytes();
    let end_index = start_index + remaining.len() - 1;
    let str = str::from_utf8(remaining).map_err(|error| ReadDigitError::Utf8Error {
        start: start_index,
        end: end_index,
        error,
        bytes: bytes_to_string(remaining),
    })?;

    // remove all underscores
    let str = str.replace('_', "");

    // Otherwise it skips over the next character which could be important
    parser.index -= 1;

    if str.contains('.') {
        // float
        let f = str.parse().map_err(|e| ReadDigitError::FloatError {
            start: start_index,
            end: end_index,
            error: e,
            digits: str,
        })?;
        Ok(Digit::Float(f))
    } else {
        let unsigned = str.parse().map_err(|e| ReadDigitError::IntError {
            start: start_index,
            end: end_index,
            error: e,
            digits: str,
        })?;
        Ok(Digit::Int(unsigned))
    }
}

impl StrReadWrite for bool {
    async fn read_str<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        if let Ok(()) = parser.expect_bytes(b"true").await {
            Ok(true)
        } else if let Ok(()) = parser.expect_bytes(b"false").await {
            Ok(false)
        } else {
            Err(ReadValueError::InvalidBool {
                index: parser.index,
            })
        }
    }

    fn write_str(&self, writer: &mut IndentWriter) {
        if *self {
            writer.append("true");
        } else {
            writer.append("false");
        }
    }
}

macro_rules! int_impl {
    ($ty:ty) => {
        impl StrReadWrite for $ty {
            async fn read_str<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
                let start = parser.index;
                let error = match read_digit(parser).await {
                    Ok(Digit::Int(int)) if int < Self::MIN as i128 || int > Self::MAX as i128 => {
                        ReadDigitError::OutsideRange {
                            ty: stringify!($ty),
                            min: Self::MIN.to_string(),
                            max: Self::MAX.to_string(),
                            got: int.to_string(),
                        }
                    }
                    Ok(Digit::Int(int)) => {
                        return Ok(int as Self);
                    }
                    Ok(Digit::Float(float)) => ReadDigitError::UnexpectedFloat {
                        ty: stringify!($ty),
                        got: float.to_string(),
                    },
                    Err(e) => e,
                };

                Err(ReadValueError::InvalidDigit {
                    index: start,
                    error,
                })
            }

            fn write_str(&self, writer: &mut IndentWriter) {
                writer.append(&self.to_string())
            }
        }
    };
}
macro_rules! float_impl {
    ($ty:ty) => {
        impl StrReadWrite for $ty {
            async fn read_str<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
                let start = parser.index;
                match read_digit(parser).await {
                    Ok(Digit::Int(int)) => Ok(int as Self),
                    Ok(Digit::Float(float)) => Ok(float as Self),
                    Err(e) => Err(ReadValueError::InvalidDigit {
                        index: start,
                        error: e,
                    }),
                }
            }

            fn write_str(&self, writer: &mut IndentWriter) {
                writer.append(&self.to_string())
            }
        }
    };
}
int_impl!(i8);
int_impl!(u8);
int_impl!(i16);
int_impl!(u16);
int_impl!(i32);
int_impl!(u32);
int_impl!(i64);
int_impl!(u64);
float_impl!(f32);
float_impl!(f64);

impl<T> StrReadWrite for std::num::NonZero<T>
where
    T: StrReadWrite + std::num::ZeroablePrimitive,
{
    async fn read_str<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        let t = T::read_str(parser).await?;
        Self::new(t).ok_or(ReadValueError::NonZeroZero {
            index: parser.index,
        })
    }

    fn write_str(&self, writer: &mut IndentWriter) {
        self.get().write_str(writer);
    }
}

macro_rules! vec_impl {
    ($ty:ty [ $item_type:ty; $count:literal ]) => {
        impl StrReadWrite for $ty {
            async fn read_str<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
                let mut array = [0 as $item_type; $count];
                for i in 0..$count {
                    array[i] = <$item_type>::read_str(parser).await?;
                    // not the last one, read a space
                    if i < $count - 1 {
                        if !parser.skip_whitespace().await {
                            // didnt manage to skip whitespace
                            return Err(ReadValueError::ExpectedWhitespace {
                                index: parser.index,
                            });
                        }
                    }
                }
                Ok(Self::from_array(array))
            }

            fn write_str(&self, writer: &mut IndentWriter) {
                let arr = self.to_array();
                for i in 0..$count {
                    writer.append(&arr[i].to_string());
                    // not the last one, print a space
                    if i < $count - 1 {
                        writer.append(" ");
                    }
                }
            }
        }
    };
}
vec_impl!(Vec2 [ f32; 2 ]);
vec_impl!(IVec2 [ i32; 2 ]);
vec_impl!(UVec2 [ u32; 2 ]);

impl StrReadWrite for &str {
    async fn read_str<'a>(_parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        panic!("cant read a &str: try read a String instead");
    }

    fn write_str(&self, writer: &mut IndentWriter) {
        writer.append("\"");
        writer.append(self);
        writer.append("\"");
    }
}
impl StrReadWrite for String {
    async fn read_str<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        let start_index = parser.index;
        parser
            .expect_bytes(b"\"")
            .await
            .map_err(|_| ReadValueError::UnstartedString { index: start_index })?;

        let str = parser
            .parse_until_from_string(|b| b == b'"')
            .await
            .map_err(ReadValueError::InvalidString)?;
        // EOF can cause the above to terminate before a " is found
        if parser.previous() != Some(b'"') {
            return Err(ReadValueError::UnterminatedString { index: start_index });
        }

        Ok(str)
    }

    fn write_str(&self, writer: &mut IndentWriter) {
        self.as_str().write_str(writer);
    }
}

impl StrReadWrite for Identifier {
    async fn read_str<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        parser
            .parse_until_from_string(|b| !char::from_u32(b as u32).is_some_and(Self::is_valid_char))
            .await
            .map_err(|x| x.into())
    }

    fn write_str(&self, writer: &mut IndentWriter) {
        self.to_string().write_str(writer);
    }
}

impl<T: StrReadWrite> StrReadWrite for &[T] {
    async fn read_str<'a>(_parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        panic!("cant read a &[T]: try read a Vec<T> instead");
    }

    fn write_str(&self, writer: &mut IndentWriter) {
        writer.append("[");
        writer.indent();
        for item in self.iter() {
            writer.newline();
            item.write_str(writer);
            writer.append(";");
        }
        writer.unindent();
        writer.append("]");
    }
}
impl<T: StrReadWrite> StrReadWrite for Vec<T> {
    async fn read_str<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        let start_index = parser.index;
        parser
            .expect_bytes(b"[")
            .await
            .map_err(|_| ReadValueError::UnstartedArray { index: start_index })?;

        let mut arr = vec![];
        loop {
            parser.skip_whitespace().await;
            if parser.peek_read(b']').await? {
                break;
            }

            // next item
            let item = T::read_str(parser).await?;
            arr.push(item);

            parser.skip_whitespace().await;
            // try consume either a ; or a ]
            if parser.peek_read(b']').await? {
                break;
            }
            parser
                .expect_bytes(b";")
                .await
                .map_err(ReadValueError::InvalidArraySeparator)?;
        }

        Ok(arr)
    }

    fn write_str(&self, writer: &mut IndentWriter) {
        self.as_slice().write_str(writer);
    }
}

impl<K: StrReadWrite + Eq + std::hash::Hash, V: StrReadWrite> StrReadWrite for HashMap<K, V> {
    async fn read_str<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        let start_index = parser.index;
        parser
            .expect_bytes(b"{")
            .await
            .map_err(|_| ReadValueError::UnstartedMap { index: start_index })?;

        let mut map = HashMap::new();
        loop {
            parser.skip_whitespace().await;
            if parser.peek_read(b'}').await? {
                break;
            }

            // next item
            let key = K::read_str(parser).await?;
            parser.skip_whitespace().await;
            parser
                .expect_bytes(b"=")
                .await
                .map_err(ReadValueError::InvalidMapKeySeparator)?;
            parser.skip_whitespace().await;
            let value = V::read_str(parser).await?;
            map.insert(key, value);

            parser.skip_whitespace().await;
            // try consume either a ; or a }
            if parser.peek_read(b'}').await? {
                break;
            }
            parser
                .expect_bytes(b";")
                .await
                .map_err(ReadValueError::InvalidMapSeparator)?;
        }

        Ok(map)
    }

    fn write_str(&self, writer: &mut IndentWriter) {
        writer.append("{");
        writer.indent();
        for (key, value) in self {
            writer.newline();
            key.write_str(writer);
            writer.append(" = ");
            value.write_str(writer);
            writer.append(";");
        }
        writer.unindent();
        writer.append("}");
    }
}
