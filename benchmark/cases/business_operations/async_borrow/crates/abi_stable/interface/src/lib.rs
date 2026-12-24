//! Checked service contract for async borrow.
#![allow(non_camel_case_types)]
use abi_stable::{library::RootModule, sabi_types::VersionStrings, std_types::RBox, StableAbi};

// The boxed task owns its suspended state but only borrows the two inputs.
pub type Task<'a> = Resume_TO<'a, RBox<()>>;
pub type WakeRef<'a> = Notify_TO<'a, abi_stable::RRef<'a, ()>>;

// abi_stable 0.11 generates the trait impl inside a named const.
#[allow(non_local_definitions)]
mod contracts {
    #[abi_stable::sabi_trait]
    pub trait Notify {
        #[sabi(last_prefix_field)]
        fn notify(&self);
    }

    impl Notify for std::task::Waker {
        fn notify(&self) {
            self.wake_by_ref();
        }
    }
    #[abi_stable::sabi_trait]
    pub trait Resume: Send + Unpin {
        #[sabi(last_prefix_field)]
        fn poll_once(&mut self, signal: crate::WakeRef<'_>) -> abi_stable::std_types::ROption<u64>;
    }

    #[abi_stable::sabi_trait]
    pub trait Operation {
        #[sabi(last_prefix_field)]
        fn invoke<'a>(
            &'a self,
            request: abi_stable::std_types::RSlice<'a, u8>,
            context: &'a u64,
        ) -> crate::Task<'a>;
    }
}
pub use contracts::{Notify_TO, Operation, Operation_TO, Resume, Resume_TO};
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
    const BASE_NAME: &'static str = "business_operations_async_borrow_abi_stable";
    const NAME: &'static str = "business_operations_async_borrow_abi_stable_factory";
    const VERSION_STRINGS: VersionStrings = abi_stable::package_version_strings!();
}

pub fn load(path: &std::path::Path) -> Factory_Ref {
    // Check the provider header and ABI before using the factory.
    abi_stable::library::lib_header_from_path(path)
        .unwrap()
        .init_root_module::<Factory_Ref>()
        .unwrap()
}
