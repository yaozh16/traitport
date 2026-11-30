//! Public contract and image binding for this case and implementation only.
#![allow(non_camel_case_types)]
use abi_stable::{library::RootModule, sabi_types::VersionStrings, std_types::RBox, StableAbi};

// abi_stable 0.11.3 generates a trait impl inside a named const.
#[allow(non_local_definitions)]
mod plugin_trait {
    #[abi_stable::sabi_trait]
    pub trait PluginTraitA {
        #[sabi(last_prefix_field)]
        fn build(&self, request: u64) -> crate::Report;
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
    pub create: extern "C" fn(seed: u64) -> Object,
}
impl RootModule for Factory_Ref {
    abi_stable::declare_root_module_statics!(Factory_Ref);
    const BASE_NAME: &'static str = "benchmark_complex_value_calls/owned_result";
    const NAME: &'static str = "benchmark_complex_value_calls/owned_result_factory";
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

#[repr(C)]
#[derive(abi_stable::StableAbi)]
pub struct Report {
    pub id: u64,
    pub title: abi_stable::std_types::RString,
    pub tags: abi_stable::std_types::RVec<abi_stable::std_types::RString>,
    pub values: abi_stable::std_types::RVec<u64>,
}
