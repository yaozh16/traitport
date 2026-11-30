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

pub fn verify_adapted<T>(
    inputs: &[T],
    expected: &[u64],
    mut inspect: impl FnMut(&T) -> u64,
    digest: impl Fn(&T) -> u64,
) {
    // Read the exact typed object sent to the framework, not a separate source corpus.
    for (index, (input, expected)) in inputs.iter().zip(expected).enumerate() {
        assert_eq!(digest(input), *expected, "adapted input {index}");
        assert_eq!(inspect(input), *expected, "adapted result {index}");
        assert_eq!(digest(input), *expected, "adapted input mutated at {index}");
    }
}
