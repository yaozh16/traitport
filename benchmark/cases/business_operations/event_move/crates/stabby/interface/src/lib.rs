//! Checked Stabby contract for event move.
use stabby::libloading::StabbyLibrary;
#[stabby::stabby]
pub struct Event {
    pub id: u64,
    pub bytes: stabby::vec::Vec<u8>,
}

#[stabby::stabby]
#[repr(u8)]
pub enum Receipt {
    Appended(u64),
    Rejected(u64),
}

#[stabby::stabby(checked)]
pub trait Operation {
    extern "C" fn append(&self, event: Event) -> Receipt;
}

pub type Object = stabby::dynptr!(stabby::boxed::Box<dyn Operation>);
type Factory = extern "C" fn() -> Object;

/// Keep the library mapped until process exit so object destructors stay callable.
///
/// # Safety
/// The path must designate a trusted benchmark library for this operation.
pub unsafe fn load(path: &std::path::Path) -> Factory {
    let image = Box::leak(Box::new(unsafe { libloading::Library::new(path) }.unwrap()));
    unsafe { *image.get_stabbied::<Factory>(b"create").unwrap() }
}
