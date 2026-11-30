//! Host encoder for the length-prefixed Wasm input contract.
use super::workload::{Header, Payload, TAG_COUNT, TAG_LENGTH, TITLE_LENGTH, VALUE_COUNT};
pub const CAPACITY: usize =
    8 + 8 + TITLE_LENGTH + 8 + TAG_COUNT * (8 + TAG_LENGTH) + 8 + VALUE_COUNT * 8;

struct Writer<'a> {
    bytes: &'a mut [u8],
    offset: usize,
}
impl Writer<'_> {
    fn word(&mut self, value: u64) {
        self.bytes[self.offset..self.offset + 8].copy_from_slice(&value.to_le_bytes());
        self.offset += 8;
    }
    fn text(&mut self, value: &[u8]) {
        self.word(value.len() as u64);
        self.bytes[self.offset..self.offset + value.len()].copy_from_slice(value);
        self.offset += value.len();
    }
}
pub fn encode(header: &Header, payload: &Payload, bytes: &mut [u8]) -> (usize, usize) {
    let mut writer = Writer { bytes, offset: 0 };
    writer.word(header.id);
    writer.text(header.title.as_bytes());
    // Two argument views share one allocation and preserve the complete record's byte order.
    let header_length = writer.offset;
    writer.word(payload.tags.len() as u64);
    for tag in &payload.tags {
        writer.text(tag.as_bytes());
    }
    writer.word(payload.values.len() as u64);
    for &value in &payload.values {
        writer.word(value);
    }
    (header_length, writer.offset - header_length)
}
