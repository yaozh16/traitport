//! Guest-local input bounds and field digest.
pub const TITLE_LENGTH: usize = 128;
pub const TAG_COUNT: usize = 8;
pub const TAG_LENGTH: usize = 128;
pub const VALUE_COUNT: usize = 128;

pub struct Digest(u64);
impl Digest {
    pub fn new() -> Self {
        Self(0)
    }
    pub fn push(&mut self, value: u64) {
        self.0 = self.0.rotate_left(5).wrapping_add(value);
    }
    pub fn bytes(&mut self, bytes: &[u8]) {
        self.push(bytes.len() as u64);
        for &byte in bytes {
            self.push(u64::from(byte));
        }
    }
    pub fn finish(self) -> u64 {
        self.0
    }
}
