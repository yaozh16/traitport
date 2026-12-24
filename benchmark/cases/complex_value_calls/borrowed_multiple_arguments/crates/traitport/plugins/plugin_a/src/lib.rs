//! Decode the borrowed input and inspect every field through TraitPort's value interface.

mod workload;
#[derive(Default)]
struct Inspector;
impl api::Inspector for Inspector {
    fn inspect(&self, header: &api::Header, payload: &api::Payload) -> u64 {
        workload::Digest::record(
            header.id,
            header.title.as_bytes(),
            payload.tags.iter().map(|tag| tag.as_bytes()),
            &payload.values,
        )
    }
}
traitport::export!(api::InspectorModule => Inspector);
