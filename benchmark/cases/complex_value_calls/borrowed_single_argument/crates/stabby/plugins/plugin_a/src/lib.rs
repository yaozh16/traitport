//! Inspect all fields through the framework's stable borrowed record representation.
mod workload;
struct Inspector;
impl api::PluginTraitA for Inspector {
    extern "C" fn inspect(&self, record: &api::Record<'_>) -> u64 {
        workload::Digest::record(
            record.header.id,
            record.header.title.as_str().as_bytes(),
            record
                .payload
                .tags
                .as_slice()
                .iter()
                .map(|tag| tag.as_str().as_bytes()),
            record.payload.values.as_slice(),
        )
    }
}
#[stabby::export]
pub unsafe extern "C" fn create() -> api::Object {
    stabby::boxed::Box::new(Inspector).into()
}
