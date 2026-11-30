//! Public contract and image binding for this case and implementation only.
#![allow(non_camel_case_types)]
use abi_stable::{library::RootModule, sabi_types::VersionStrings, std_types::RBox, StableAbi};

// abi_stable 0.11.3 generates a trait impl inside a named const.
#[allow(non_local_definitions)]
mod plugin_trait {
    #[abi_stable::sabi_trait]
    pub trait PluginTraitA {
        /// Base address of the collection's contiguous, eight-byte object states.
        fn state_base(&self) -> *const ();

        /// # Safety
        /// The state must point to an object in this live collection.
        #[sabi(last_prefix_field)]
        unsafe fn call(&self, state: *const (), input: u64) -> u64;
    }
}

pub use plugin_trait::{PluginTraitA, PluginTraitA_CTO, PluginTraitA_TO, PluginTraitA_trait};
pub type Collection = PluginTraitA_TO<'static, RBox<()>>;
#[repr(C)]
#[derive(StableAbi)]
#[sabi(kind(Prefix(prefix_ref = Factory_Ref)))]
#[sabi(missing_field(panic))]
pub struct Factory {
    #[sabi(last_prefix_field)]
    pub create: extern "C" fn(first_seed: u64, count: u32) -> Collection,
}
impl RootModule for Factory_Ref {
    abi_stable::declare_root_module_statics!(Factory_Ref);
    const BASE_NAME: &'static str = "benchmark_random_object_calls/one_implementation";
    const NAME: &'static str = "benchmark_random_object_calls/one_implementation_factory";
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
