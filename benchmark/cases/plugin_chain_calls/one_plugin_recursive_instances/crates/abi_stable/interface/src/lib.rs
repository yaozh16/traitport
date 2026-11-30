//! Public contract and image binding for this case and implementation only.
#![allow(non_camel_case_types)]
use abi_stable::{library::RootModule, sabi_types::VersionStrings, std_types::RBox, StableAbi};

// abi_stable 0.11.3 generates a trait impl inside a named const.
#[allow(non_local_definitions)]
mod plugin_trait {
    #[abi_stable::sabi_trait]
    pub trait PluginTraitA {
        #[sabi(last_prefix_field)]
        fn call(&self, input: &[u64; 2]) -> u64;
    }
}

pub use plugin_trait::{PluginTraitA, PluginTraitA_CTO, PluginTraitA_TO, PluginTraitA_trait};
pub type Object = PluginTraitA_TO<'static, RBox<()>>;
#[repr(C)]
#[derive(StableAbi)]
#[sabi(kind(Prefix(prefix_ref = Factory_Ref)))]
#[sabi(missing_field(panic))]
pub struct Factory {
    #[sabi(last_prefix_field)]
    pub create:
        extern "C" fn(depth: u32, path: abi_stable::std_types::RSlice<'_, u8>, seed: u64) -> Object,
}
impl RootModule for Factory_Ref {
    abi_stable::declare_root_module_statics!(Factory_Ref);
    const BASE_NAME: &'static str = "benchmark_plugin_chain_calls/one_plugin_recursive_instances";
    const NAME: &'static str =
        "benchmark_plugin_chain_calls/one_plugin_recursive_instances_factory";
    const VERSION_STRINGS: VersionStrings = abi_stable::package_version_strings!();
}
pub fn load(path: &std::path::Path) -> Factory_Ref {
    // Load each image's checked root independently; RootModule's global cache
    // would otherwise reuse the first implementation in a multi-plugin case.
    abi_stable::library::lib_header_from_path(path)
        .unwrap()
        .init_root_module::<Factory_Ref>()
        .unwrap()
}

/// Construct an instance in the selected image and pass along the path for its child.
pub fn create(factory: Factory_Ref, depth: u32, path: &[u8], seed: u64) -> Object {
    (factory.create())(depth, path.into(), seed)
}
