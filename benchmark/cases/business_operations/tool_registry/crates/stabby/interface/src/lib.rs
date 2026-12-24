//! Checked Stabby contract for tool registry.
use stabby::libloading::StabbyLibrary;
#[stabby::stabby]
pub struct Spec {
    pub name: stabby::string::String,
    pub id: u64,
    pub executor: u64,
}

#[stabby::stabby(checked)]
pub trait Operation {
    extern "C" fn describe(&self, id: u64, variant: u64) -> Spec;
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
