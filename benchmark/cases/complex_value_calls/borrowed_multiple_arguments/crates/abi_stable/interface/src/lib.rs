//! Stable ABI borrowed record fields and the inspector contract.
#![allow(non_camel_case_types)]

use abi_stable::{library::RootModule, sabi_types::VersionStrings, std_types::RBox, StableAbi};

// abi_stable 0.11.3 generates a trait impl inside a named const.
#[allow(non_local_definitions)]
mod plugin_trait {
    #[abi_stable::sabi_trait]
    pub trait PluginTraitA {
        #[sabi(last_prefix_field)]
        fn inspect(&self, header: &crate::Header<'_>, payload: &crate::Payload<'_>) -> u64;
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
    pub create: extern "C" fn() -> Object,
}
impl RootModule for Factory_Ref {
    abi_stable::declare_root_module_statics!(Factory_Ref);
    const BASE_NAME: &'static str = "benchmark_complex_value_calls/borrowed_multiple_arguments";
    const NAME: &'static str = "benchmark_complex_value_calls/borrowed_multiple_arguments_factory";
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

#[derive(abi_stable::StableAbi)]
#[repr(C)]
pub struct Header<'a> {
    pub id: u64,
    pub title: abi_stable::std_types::RStr<'a>,
}
#[derive(abi_stable::StableAbi)]
#[repr(C)]
pub struct Payload<'a> {
    pub tags: abi_stable::std_types::RSlice<'a, abi_stable::std_types::RStr<'a>>,
    pub values: abi_stable::std_types::RSlice<'a, u64>,
}
#[derive(abi_stable::StableAbi)]
#[repr(C)]
pub struct Record<'a> {
    pub header: Header<'a>,
    pub payload: Payload<'a>,
}

pub use abi_stable::std_types::RStr;
