//! Decode the borrowed input and inspect every field through TraitPort's value interface.

mod workload;
#[derive(Default)]
struct Inspector;
impl api::Inspector for Inspector {
    fn inspect(&self, record: &api::Record) -> u64 {
        workload::Digest::record(
            record.header.id,
            record.header.title.as_bytes(),
            record.payload.tags.iter().map(|tag| tag.as_bytes()),
            &record.payload.values,
        )
    }
}
traitport::export!(api::InspectorModule => Inspector);
