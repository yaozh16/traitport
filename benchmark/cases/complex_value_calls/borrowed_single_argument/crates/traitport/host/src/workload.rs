//! Host-owned input corpus, reference digest and measured inspection loop.
use std::hint::black_box;

pub const INPUT_COUNT: usize = 64;
pub const TEXT_LENGTHS: [usize; 4] = [8, 16, 32, 128];
pub const TAG_COUNTS: [usize; 4] = [1, 2, 4, 8];
pub const VALUE_COUNTS: [usize; 4] = [4, 16, 32, 128];

#[derive(Clone, Debug, PartialEq)]
pub struct Header {
    pub id: u64,
    pub title: String,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Payload {
    pub tags: Vec<String>,
    pub values: Vec<u64>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Record {
    pub header: Header,
    pub payload: Payload,
}
impl Record {
    pub fn new(index: u64) -> Self {
        // Three base-4 digits enumerate all 64 combinations.
        let row = index as usize % 64;
        let title = row % 4;
        let tags = row / 4 % 4;
        let values = row / 16;
        let tag_start = title + tags + values;
        let text = |offset: u64, length: usize| {
            (0..length)
                .map(|i| char::from(b'a' + ((index + offset + i as u64) % 26) as u8))
                .collect()
        };
        Self {
            header: Header {
                id: index + 17,
                title: text(0, TEXT_LENGTHS[title]),
            },
            payload: Payload {
                tags: (0..TAG_COUNTS[tags])
                    .map(|t| text(t as u64 * 3, TEXT_LENGTHS[(tag_start + t) % 4]))
                    .collect(),
                values: (0..VALUE_COUNTS[values])
                    .map(|j| index * 7919 + j as u64 * 17 + 31)
                    .collect(),
            },
        }
    }
    pub fn digest(&self) -> u64 {
        Digest::record(
            self.header.id,
            self.header.title.as_bytes(),
            self.payload.tags.iter().map(|tag| tag.as_bytes()),
            &self.payload.values,
        )
    }
}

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

pub fn inputs() -> Vec<Record> {
    (0..INPUT_COUNT as u64).map(Record::new).collect()
}

pub fn run(count: u64, mut inspect: impl FnMut(usize) -> u64) -> u64 {
    let mut checksum = 0u64;
    for i in 0..count {
        let result = black_box(inspect(i as usize % INPUT_COUNT));
        checksum = checksum.rotate_left(7) ^ result;
    }
    black_box(checksum)
}

// Prepare this framework's input containers before the inspection loop.
impl From<Record> for api::Record {
    fn from(record: Record) -> Self {
        Self {
            header: api::Header {
                id: record.header.id,
                title: record.header.title.into(),
            },
            payload: api::Payload {
                tags: record.payload.tags.into_iter().map(Into::into).collect(),
                values: record.payload.values.into(),
            },
        }
    }
}
