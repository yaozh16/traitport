//! Inspect a native borrowed record through dyn-loader's trait object.
mod workload;
struct Inspector;
impl api::PluginTraitA for Inspector {
    fn inspect(&self, record: &api::Record) -> u64 {
        workload::Digest::record(
            record.header.id,
            record.header.title.as_bytes(),
            record.payload.tags.iter().map(|tag| tag.as_bytes()),
            &record.payload.values,
        )
    }
}
#[no_mangle]
pub extern "C" fn benchmark_factory() -> api::AbiStableDynRef {
    api::export(std::sync::Arc::new(|| api::Object::new(Inspector)))
}
