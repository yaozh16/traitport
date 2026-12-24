//! Checked Stabby contract for stream reset.
use stabby::libloading::StabbyLibrary;

// A stack-borrowed receiver limits the visitor and each row to the synchronous call.
#[stabby::stabby(checked)]
pub trait Visitor {
    extern "C" fn visit(&mut self, bytes: stabby::slice::Slice<'_, u8>) -> bool;
}
impl<F: FnMut(&[u8]) -> bool> Visitor for F {
    extern "C" fn visit(&mut self, bytes: stabby::slice::Slice<'_, u8>) -> bool {
        self(&bytes)
    }
}
pub type Receiver<'a> = stabby::dynptr!(&'a mut dyn Visitor);

#[stabby::stabby(checked)]
pub trait Operation {
    extern "C" fn stream(&self, seed: u64, visitor: Receiver<'_>) -> u64;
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
