//! Checked Stabby contract for poll ready.
use stabby::libloading::StabbyLibrary;

#[stabby::stabby(checked)]
pub trait Operation {
    extern "C" fn descriptor(&self) -> i32;
    extern "C" fn signal(&self);
    extern "C" fn drain(&self) -> u64;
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
