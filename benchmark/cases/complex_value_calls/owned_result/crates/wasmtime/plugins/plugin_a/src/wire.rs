//! Encode this guest report into an independently owned little-endian reply.
use crate::Report;
pub fn encode(report: &Report) -> Vec<u8> {
    let capacity = 4 * std::mem::size_of::<u64>()
        + report.title.len()
        + report
            .tags
            .iter()
            .map(|tag| std::mem::size_of::<u64>() + tag.len())
            .sum::<usize>()
        + report.values.len() * std::mem::size_of::<u64>();
    let mut bytes = Vec::with_capacity(capacity);
    bytes.extend_from_slice(&report.id.to_le_bytes());
    put_bytes(&mut bytes, report.title.as_bytes());
    put_len(&mut bytes, report.tags.len());
    for tag in &report.tags {
        put_bytes(&mut bytes, tag.as_bytes());
    }
    put_len(&mut bytes, report.values.len());
    for value in &report.values {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    bytes
}
fn put_len(bytes: &mut Vec<u8>, len: usize) {
    bytes.extend_from_slice(&(len as u64).to_le_bytes());
}
fn put_bytes(bytes: &mut Vec<u8>, value: &[u8]) {
    put_len(bytes, value.len());
    bytes.extend_from_slice(value);
}
