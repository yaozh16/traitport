//! Guest reader for this plugin's length-prefixed input contract.
use super::workload::{Digest, TAG_COUNT, TAG_LENGTH, TITLE_LENGTH, VALUE_COUNT};
pub const CAPACITY: usize =
    8 + 8 + TITLE_LENGTH + 8 + TAG_COUNT * (8 + TAG_LENGTH) + 8 + VALUE_COUNT * 8;

struct Reader<'a> {
    bytes: &'a [u8],
    offset: usize,
}
impl<'a> Reader<'a> {
    fn word(&mut self) -> u64 {
        let value =
            u64::from_le_bytes(self.bytes[self.offset..self.offset + 8].try_into().unwrap());
        self.offset += 8;
        value
    }
    fn text(&mut self) -> &'a [u8] {
        let length = self.word() as usize;
        let text = &self.bytes[self.offset..self.offset + length];
        self.offset += length;
        text
    }
}
pub fn inspect(header: &[u8], payload: &[u8]) -> u64 {
    let mut reader = Reader {
        bytes: header,
        offset: 0,
    };
    let mut digest = Digest::new();
    digest.push(reader.word());
    digest.bytes(reader.text());
    // Continue the same record digest across the second borrowed argument.
    let mut reader = Reader {
        bytes: payload,
        offset: 0,
    };
    let tags = reader.word();
    digest.push(tags);
    for _ in 0..tags {
        digest.bytes(reader.text());
    }
    let values = reader.word();
    digest.push(values);
    for _ in 0..values {
        digest.push(reader.word());
    }
    digest.finish()
}
