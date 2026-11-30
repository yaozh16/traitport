//! Inspect all fields through the framework's stable borrowed record representation.
mod workload;
struct Inspector;
impl api::PluginTraitA for Inspector {
    fn inspect(&self, header: &api::Header<'_>, payload: &api::Payload<'_>) -> u64 {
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
use abi_stable::prefix_type::PrefixTypeTrait;
extern "C" fn create() -> api::Object {
    api::PluginTraitA_TO::from_value(Inspector, abi_stable::sabi_trait::TD_Opaque)
}
#[abi_stable::export_root_module]
pub fn factory() -> api::Factory_Ref {
    api::Factory { create }.leak_into_prefix()
}
