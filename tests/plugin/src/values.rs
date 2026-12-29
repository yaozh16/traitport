//! Stable values declared independently from the host, including nested ownership.
use traitport::data::{String, Vec};

#[repr(C)]
#[derive(traitport::AbiOwned)]
pub struct Document {
    pub text: String,
    pub nested: Vec<Vec<String>>,
    pub numbers: Vec<u64>,
    pub original: usize,
}

#[traitport::interface(id = "test.owned-values", version = 1)]
pub trait Documents {
    fn address(&self, value: &Document) -> usize;
    fn exchange(&mut self, value: Document) -> Document;
    fn build(&self, seed: u64) -> Document;
    fn number(&self, value: &Document, index: Option<usize>) -> Result<u64, usize>;
}

#[derive(Default)]
pub struct Store;
impl Documents for Store {
    fn address(&self, value: &Document) -> usize {
        value.text.as_ptr() as usize
    }
    fn exchange(&mut self, mut value: Document) -> Document {
        value.numbers.push(99);
        value
    }
    fn number(&self, value: &Document, index: Option<usize>) -> Result<u64, usize> {
        let index = index.unwrap_or_default();
        value.numbers.get(index).copied().ok_or(index)
    }
    fn build(&self, seed: u64) -> Document {
        let mut text = String::with_capacity(128);
        text.push_str("跨库 owned text");
        let original = text.as_ptr() as usize;
        Document {
            text,
            nested: [
                Vec::from([String::from("first"), String::from("second")]),
                Vec::new(),
            ]
            .into(),
            numbers: [seed, seed + 1].into(),
            original,
        }
    }
}
