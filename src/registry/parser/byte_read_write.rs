use std::num::NonZero;

use crate::prelude::*;

pub trait ByteReadWrite: Sized {
    async fn read_bytes<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError>;

    fn write_bytes(&self, writer: &mut Vec<u8>);
}

impl ByteReadWrite for bool {
    async fn read_bytes<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        parser.read().await.map(|x| x != 0)
    }

    fn write_bytes(&self, writer: &mut Vec<u8>) {
        writer.push(if *self { 1 } else { 0 });
    }
}
impl ByteReadWrite for i8 {
    async fn read_bytes<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        parser.read().await.map(|x| x.cast_signed())
    }

    fn write_bytes(&self, writer: &mut Vec<u8>) {
        writer.push(self.cast_unsigned());
    }
}
impl ByteReadWrite for u8 {
    async fn read_bytes<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        parser.read().await
    }

    fn write_bytes(&self, writer: &mut Vec<u8>) {
        writer.push(*self);
    }
}
impl ByteReadWrite for i16 {
    async fn read_bytes<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        parser.read_many().await.cloned().map(i16::from_be_bytes)
    }

    fn write_bytes(&self, writer: &mut Vec<u8>) {
        writer.extend_from_slice(&self.to_be_bytes());
    }
}
impl ByteReadWrite for u16 {
    async fn read_bytes<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        parser.read_many().await.cloned().map(u16::from_be_bytes)
    }

    fn write_bytes(&self, writer: &mut Vec<u8>) {
        writer.extend_from_slice(&self.to_be_bytes());
    }
}
impl ByteReadWrite for i32 {
    async fn read_bytes<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        parser.read_many().await.cloned().map(i32::from_be_bytes)
    }

    fn write_bytes(&self, writer: &mut Vec<u8>) {
        writer.extend_from_slice(&self.to_be_bytes());
    }
}
impl ByteReadWrite for u32 {
    async fn read_bytes<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        parser.read_many().await.cloned().map(u32::from_be_bytes)
    }

    fn write_bytes(&self, writer: &mut Vec<u8>) {
        writer.extend_from_slice(&self.to_be_bytes());
    }
}
impl ByteReadWrite for i64 {
    async fn read_bytes<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        parser.read_many().await.cloned().map(i64::from_be_bytes)
    }

    fn write_bytes(&self, writer: &mut Vec<u8>) {
        writer.extend_from_slice(&self.to_be_bytes());
    }
}
impl ByteReadWrite for u64 {
    async fn read_bytes<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        parser.read_many().await.cloned().map(u64::from_be_bytes)
    }

    fn write_bytes(&self, writer: &mut Vec<u8>) {
        writer.extend_from_slice(&self.to_be_bytes());
    }
}
impl<T> ByteReadWrite for NonZero<T>
where
    T: ByteReadWrite + std::num::ZeroablePrimitive,
{
    async fn read_bytes<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        let t: T = T::read_bytes(parser).await?;
        NonZero::new(t).ok_or(ReadValueError::NonZeroZero {
            index: parser.index,
        })
    }

    fn write_bytes(&self, writer: &mut Vec<u8>) {
        self.get().write_bytes(writer)
    }
}
impl ByteReadWrite for IVec2 {
    async fn read_bytes<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        let x = i32::read_bytes(parser).await?;
        let y = i32::read_bytes(parser).await?;
        Ok(IVec2::new(x, y))
    }

    fn write_bytes(&self, writer: &mut Vec<u8>) {
        self.x.write_bytes(writer);
        self.y.write_bytes(writer);
    }
}
impl ByteReadWrite for UVec2 {
    async fn read_bytes<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        let x = u32::read_bytes(parser).await?;
        let y = u32::read_bytes(parser).await?;
        Ok(UVec2::new(x, y))
    }

    fn write_bytes(&self, writer: &mut Vec<u8>) {
        self.x.write_bytes(writer);
        self.y.write_bytes(writer);
    }
}

impl ByteReadWrite for f32 {
    async fn read_bytes<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        parser.read_many().await.cloned().map(f32::from_be_bytes)
    }

    fn write_bytes(&self, writer: &mut Vec<u8>) {
        writer.extend_from_slice(&self.to_be_bytes());
    }
}
impl ByteReadWrite for f64 {
    async fn read_bytes<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        parser.read_many().await.cloned().map(f64::from_be_bytes)
    }

    fn write_bytes(&self, writer: &mut Vec<u8>) {
        writer.extend_from_slice(&self.to_be_bytes());
    }
}
impl ByteReadWrite for Vec2 {
    async fn read_bytes<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        let x = f32::read_bytes(parser).await?;
        let y = f32::read_bytes(parser).await?;
        Ok(Vec2::new(x, y))
    }

    fn write_bytes(&self, writer: &mut Vec<u8>) {
        self.x.write_bytes(writer);
        self.y.write_bytes(writer);
    }
}

impl ByteReadWrite for &str {
    async fn read_bytes<'a>(_parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        panic!("cant read a str: try read a String instead");
    }

    fn write_bytes(&self, writer: &mut Vec<u8>) {
        writer.extend_from_slice(self.as_bytes());
        writer.push(0);
    }
}
impl ByteReadWrite for String {
    async fn read_bytes<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        parser
            .parse_until_from_string(|b| b == 0)
            .await
            .map_err(|x| x.into())
    }

    fn write_bytes(&self, writer: &mut Vec<u8>) {
        self.as_str().write_bytes(writer);
    }
}
impl ByteReadWrite for Identifier {
    async fn read_bytes<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        parser
            .parse_until_from_string(|b| b == 0)
            .await
            .map_err(|x| x.into())
    }

    fn write_bytes(&self, writer: &mut Vec<u8>) {
        self.to_string().write_bytes(writer);
    }
}

impl<T: ByteReadWrite> ByteReadWrite for &[T] {
    async fn read_bytes<'a>(_parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        panic!("cant read a &[T]: try read a Vec<T> instead");
    }

    fn write_bytes(&self, writer: &mut Vec<u8>) {
        (self.len() as u32).write_bytes(writer);
        for item in self.iter() {
            item.write_bytes(writer);
        }
    }
}

impl<T: ByteReadWrite> ByteReadWrite for Vec<T> {
    async fn read_bytes<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        let len = u32::read_bytes(parser).await?;
        // if a vec requires over 4 megabytes i think something is wrong
        if len as usize * size_of::<T>() > 4_000_000 {
            return Err(ReadValueError::OverAllocationBudget {
                index: parser.index,
                value: len as usize,
            });
        }

        let mut vec = Vec::with_capacity(len as usize);
        for _ in 0..len {
            let value = T::read_bytes(parser).await?;
            vec.push(value);
        }

        Ok(vec)
    }

    fn write_bytes(&self, writer: &mut Vec<u8>) {
        self.as_slice().write_bytes(writer);
    }
}

impl<K: ByteReadWrite + Eq + std::hash::Hash, V: ByteReadWrite> ByteReadWrite for HashMap<K, V> {
    async fn read_bytes<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        let len = u32::read_bytes(parser).await?;
        // if a hashmap requires over half a megabyte i think something is wrong
        if len as usize * size_of::<V>() > 500_000 {
            return Err(ReadValueError::OverAllocationBudget {
                index: parser.index,
                value: len as usize,
            });
        }

        let mut map = HashMap::with_capacity(len as usize);
        for _ in 0..len {
            let key = K::read_bytes(parser).await?;
            let value = V::read_bytes(parser).await?;
            map.insert(key, value);
        }

        Ok(map)
    }

    fn write_bytes(&self, writer: &mut Vec<u8>) {
        (self.len() as u32).write_bytes(writer);
        for (key, value) in self.iter() {
            key.write_bytes(writer);
            value.write_bytes(writer);
        }
    }
}
