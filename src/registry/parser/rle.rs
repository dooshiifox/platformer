use std::ops::Deref;

use crate::prelude::*;

#[derive(Debug, PartialEq, Clone, Reflect)]
pub struct RunLengthEncoding<T>(pub Arc<[T]>);

impl<T: ByteReadWrite + Clone + PartialEq> ByteReadWrite for RunLengthEncoding<T> {
    async fn read_bytes<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        let len = u32::read_bytes(parser).await?;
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
            let value = T::read_bytes(parser).await?;
            for _ in 0..count {
                vec.push(value.clone());
            }
        }

        Ok(RunLengthEncoding(vec.into()))
    }

    fn write_bytes(&self, writer: &mut Vec<u8>) {
        // encode as length and then the item
        // if the length is 0 then exit
        (self.0.len() as u32).write_bytes(writer);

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
                u8::write_bytes(&0xff, writer);
                current.write_bytes(writer);
                len -= 0xff;
            }
            u8::write_bytes(&(len as u8), writer);
            current.write_bytes(writer);
        }

        u8::write_bytes(&0, writer);
    }
}

// In text files do no RLE, just write the whole raw data.
impl<T: StrReadWrite + Clone + PartialEq> StrReadWrite for RunLengthEncoding<T> {
    async fn read_str<'a>(parser: &mut Parser<'a>) -> Result<Self, ReadValueError> {
        Vec::read_str(parser).await.map(|x| Self(x.into()))
    }

    fn write_str(&self, writer: &mut str_read_write::IndentWriter) {
        self.0.deref().write_str(writer);
    }
}
