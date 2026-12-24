//! Checked service contract for record batch.
#![allow(non_camel_case_types)]
use abi_stable::{library::RootModule, sabi_types::VersionStrings, std_types::RBox, StableAbi};

#[derive(StableAbi)]
#[repr(C)]
pub struct Record<'a> {
    pub id: u64,
    pub paths: abi_stable::std_types::RSlice<'a, abi_stable::std_types::RStr<'a>>,
}

// abi_stable 0.11 generates the trait impl inside a named const.
#[allow(non_local_definitions)]
mod contracts {
    #[abi_stable::sabi_trait]
    pub trait Operation {
        #[sabi(last_prefix_field)]
        fn inspect<'a>(&self, records: abi_stable::std_types::RSlice<'a, crate::Record<'a>>)
            -> u64;
    }
}
pub use contracts::{Operation, Operation_TO};
pub type Object = Operation_TO<'static, RBox<()>>;

#[derive(StableAbi)]
#[repr(C)]
#[sabi(kind(Prefix(prefix_ref = Factory_Ref)))]
#[sabi(missing_field(panic))]
pub struct Factory {
    #[sabi(last_prefix_field)]
    pub create: extern "C" fn() -> Object,
}

impl RootModule for Factory_Ref {
    abi_stable::declare_root_module_statics!(Factory_Ref);
    const BASE_NAME: &'static str = "business_operations_record_batch_abi_stable";
    const NAME: &'static str = "business_operations_record_batch_abi_stable_factory";
    const VERSION_STRINGS: VersionStrings = abi_stable::package_version_strings!();
}

pub fn load(path: &std::path::Path) -> Factory_Ref {
    // Check the provider header and ABI before using the factory.
    abi_stable::library::lib_header_from_path(path)
        .unwrap()
        .init_root_module::<Factory_Ref>()
        .unwrap()
}
