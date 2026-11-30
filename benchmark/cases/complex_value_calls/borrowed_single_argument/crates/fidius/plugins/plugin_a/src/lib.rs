//! Decode the record, read every field and release decoded fields before returning.
mod workload;
use api::{__fidius_PluginTraitA, PluginTraitA};
struct Inspector;
#[fidius::plugin_impl(PluginTraitA)]
impl PluginTraitA for Inspector {
    fn inspect(&self, record: api::Record) -> u64 {
        workload::Digest::record(
            record.header.id,
            record.header.title.as_bytes(),
            record.payload.tags.iter().map(|tag| tag.as_bytes()),
            &record.payload.values,
        )
    }
}
fidius::fidius_plugin_registry!();
