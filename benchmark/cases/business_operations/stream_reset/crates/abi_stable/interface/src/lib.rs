//! Checked service contract for stream reset.
#![allow(non_camel_case_types)]
use abi_stable::{library::RootModule, sabi_types::VersionStrings, std_types::RBox, StableAbi};

pub type VisitorRef<'a> = Visitor_TO<'a, abi_stable::RMut<'a, ()>>;

// abi_stable 0.11 generates the trait impl inside a named const.
#[allow(non_local_definitions)]
mod contracts {
    #[abi_stable::sabi_trait]
    pub trait Visitor {
        #[sabi(last_prefix_field)]
        fn accept(&mut self, bytes: abi_stable::std_types::RSlice<'_, u8>) -> bool;
    }
    impl<F: FnMut(&[u8]) -> bool> Visitor for F {
        fn accept(&mut self, bytes: abi_stable::std_types::RSlice<'_, u8>) -> bool {
            self(bytes.as_slice())
        }
    }

    #[abi_stable::sabi_trait]
    pub trait Operation {
        #[sabi(last_prefix_field)]
        fn stream(&self, seed: u64, visitor: crate::VisitorRef<'_>) -> u64;
    }
}
pub use contracts::{Operation, Operation_TO, Visitor_TO};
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
    const BASE_NAME: &'static str = "business_operations_stream_reset_abi_stable";
    const NAME: &'static str = "business_operations_stream_reset_abi_stable_factory";
    const VERSION_STRINGS: VersionStrings = abi_stable::package_version_strings!();
}

pub fn load(path: &std::path::Path) -> Factory_Ref {
    // Check the provider header and ABI before using the factory.
    abi_stable::library::lib_header_from_path(path)
        .unwrap()
        .init_root_module::<Factory_Ref>()
        .unwrap()
}
