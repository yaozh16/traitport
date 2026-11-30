//! Preparation-only boundary checks, including empty fields and actual input immutability.
use crate::workload::Record;

pub fn inputs() -> Vec<Record> {
    let mut records = crate::workload::inputs();
    // Extra rows exercise empty fields during preparation only.
    let mut empty_title = Record::new(0);
    empty_title.header.title.clear();
    records.push(empty_title);
    let mut empty_tags = Record::new(0);
    empty_tags.payload.tags.clear();
    records.push(empty_tags);
    let mut empty_values = Record::new(0);
    empty_values.payload.values.clear();
    records.push(empty_values);
    let mut empty_tag = Record::new(0);
    empty_tag.payload.tags[0].clear();
    records.push(empty_tag);
    records
}

pub fn verify(records: &[Record], mut inspect: impl FnMut(usize) -> u64) {
    // These checks run outside timing and verify every prepared and empty-field record.
    for (index, record) in records.iter().enumerate() {
        let expected = record.digest();
        assert_eq!(inspect(index), expected, "record {index}");
        assert_eq!(record.digest(), expected, "input mutated at record {index}");
    }
}
