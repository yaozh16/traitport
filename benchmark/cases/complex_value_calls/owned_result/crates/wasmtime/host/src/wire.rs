//! Decode the guest reply into a host-owned report before guest release.
use crate::Report;
pub fn decode(mut bytes: &[u8]) -> Report {
    let id = word(&mut bytes);
    let title = string(&mut bytes);
    let count = word(&mut bytes);
    let tags = (0..count).map(|_| string(&mut bytes)).collect();
    let count = word(&mut bytes);
    let values = (0..count).map(|_| word(&mut bytes)).collect();
    Report {
        id,
        title,
        tags,
        values,
    }
}
fn word(bytes: &mut &[u8]) -> u64 {
    let (head, rest) = bytes.split_at(8);
    *bytes = rest;
    u64::from_le_bytes(head.try_into().unwrap())
}
fn string(bytes: &mut &[u8]) -> String {
    let count = word(bytes) as usize;
    let (head, rest) = bytes.split_at(count);
    *bytes = rest;
    String::from_utf8(head.to_vec()).unwrap()
}
