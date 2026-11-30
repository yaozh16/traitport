//! Public contract and image binding for this case and implementation only.
use stabby::libloading::StabbyLibrary;
#[stabby::stabby]
pub trait PluginTraitA {
    /// Base address of the collection's contiguous, eight-byte object states.
    extern "C" fn state_base(&self) -> *const ();

    /// # Safety
    /// The state must point to an object in this live collection.
    unsafe extern "C" fn call(&self, state: *const (), input: u64) -> u64;
}
pub type Collection = stabby::dynptr!(stabby::boxed::Box<dyn PluginTraitA>);
pub type Factory = unsafe extern "C" fn(first_seed: u64, count: u32) -> Collection;
pub fn load(path: &std::path::Path) -> Factory {
    // Retain the image for the entire sample process, including object destruction.
    let image = Box::leak(Box::new(unsafe { libloading::Library::new(path) }.unwrap()));
    unsafe { *image.get_stabbied::<Factory>(b"create").unwrap() }
}
