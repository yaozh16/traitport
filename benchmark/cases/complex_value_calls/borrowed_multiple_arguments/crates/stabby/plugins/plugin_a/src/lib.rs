//! Inspect all fields through the framework's stable borrowed record representation.
mod workload;
struct Inspector;
impl api::PluginTraitA for Inspector {
    extern "C" fn inspect(&self, header: &api::Header<'_>, payload: &api::Payload<'_>) -> u64 {
        workload::Digest::record(
            header.id,
            header.title.as_str().as_bytes(),
            payload
                .tags
                .as_slice()
                .iter()
                .map(|tag| tag.as_str().as_bytes()),
            payload.values.as_slice(),
        )
    }
}
#[stabby::export]
pub unsafe extern "C" fn create() -> api::Object {
    stabby::boxed::Box::new(Inspector).into()
}
