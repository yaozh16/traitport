//! Plugin-local complete field digest for this framework.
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
    pub fn record<'a>(
        id: u64,
        title: &[u8],
        tags: impl ExactSizeIterator<Item = &'a [u8]>,
        values: &[u64],
    ) -> u64 {
        let mut digest = Self::new();
        digest.push(id);
        digest.bytes(title);
        digest.push(tags.len() as u64);
        for tag in tags {
            digest.bytes(tag);
        }
        digest.push(values.len() as u64);
        for &value in values {
            digest.push(value);
        }
        digest.finish()
    }
}
