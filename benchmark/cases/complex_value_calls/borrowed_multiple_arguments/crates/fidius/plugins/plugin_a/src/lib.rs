//! Decode the record, read every field and release decoded fields before returning.
mod workload;
use api::{__fidius_PluginTraitA, PluginTraitA};
struct Inspector;
#[fidius::plugin_impl(PluginTraitA)]
impl PluginTraitA for Inspector {
    fn inspect(&self, header: api::Header, payload: api::Payload) -> u64 {
        workload::Digest::record(
            header.id,
            header.title.as_bytes(),
            payload.tags.iter().map(|tag| tag.as_bytes()),
            &payload.values,
        )
    }
}
fidius::fidius_plugin_registry!();
