//! Checked plugin factories and host callback trait objects for both callback cases.
#![allow(non_camel_case_types)]
use abi_stable::{library::RootModule, sabi_types::VersionStrings, std_types::RBox, StableAbi};

// abi_stable 0.11.3 generates a trait impl inside a named const.
#[allow(non_local_definitions)]
mod plugin_trait {
    #[abi_stable::sabi_trait]
    pub trait PluginTraitA {
        #[sabi(last_prefix_field)]
        fn call(&self, input: u64) -> u64;
    }

    #[abi_stable::sabi_trait]
    pub trait HostCallback {
        #[sabi(last_prefix_field)]
        fn invoke(&self, input: u64) -> u64;
    }
    impl<F: Fn(u64) -> u64> HostCallback for F {
        fn invoke(&self, input: u64) -> u64 {
            self(input)
        }
    }
}

pub use plugin_trait::{HostCallback, HostCallback_TO, PluginTraitA, PluginTraitA_TO};
pub type Object = PluginTraitA_TO<'static, RBox<()>>;
pub type Callback = HostCallback_TO<'static, RBox<()>>;

#[repr(C)]
#[derive(StableAbi)]
#[sabi(kind(Prefix(prefix_ref = CallerFactory_Ref)))]
#[sabi(missing_field(panic))]
pub struct CallerFactory {
    #[sabi(last_prefix_field)]
    pub create: extern "C" fn(seed: u64, callback: Callback) -> Object,
}
impl RootModule for CallerFactory_Ref {
    abi_stable::declare_root_module_statics!(CallerFactory_Ref);
    const BASE_NAME: &'static str = "benchmark_host_callback_calls_caller";
    const NAME: &'static str = "benchmark_host_callback_calls_caller_factory";
    const VERSION_STRINGS: VersionStrings = abi_stable::package_version_strings!();
}

#[repr(C)]
#[derive(StableAbi)]
#[sabi(kind(Prefix(prefix_ref = TargetFactory_Ref)))]
#[sabi(missing_field(panic))]
pub struct TargetFactory {
    #[sabi(last_prefix_field)]
    pub create: extern "C" fn(seed: u64) -> Object,
}
impl RootModule for TargetFactory_Ref {
    abi_stable::declare_root_module_statics!(TargetFactory_Ref);
    const BASE_NAME: &'static str = "benchmark_host_callback_calls_target";
    const NAME: &'static str = "benchmark_host_callback_calls_target_factory";
    const VERSION_STRINGS: VersionStrings = abi_stable::package_version_strings!();
}

pub fn load<M: RootModule>(path: &std::path::Path) -> M {
    // Check each image separately so caller and target bind their own factories.
    abi_stable::library::lib_header_from_path(path)
        .unwrap()
        .init_root_module::<M>()
        .unwrap()
}
