//! Public contract and image binding for this case and implementation only.
use stabby::libloading::StabbyLibrary;
#[stabby::stabby]
pub trait PluginTraitA {
    extern "C" fn call(&self, input: u64) -> u64;
}
pub type Object = stabby::dynptr!(stabby::boxed::Box<dyn PluginTraitA>);
pub type Factory = unsafe extern "C" fn(seed: u64, directory: *const u8, length: usize) -> Object;
pub fn load(path: &std::path::Path) -> Factory {
    // Retain the image for the entire sample process, including object destruction.
    let image = Box::leak(Box::new(unsafe { libloading::Library::new(path) }.unwrap()));
    unsafe { *image.get_stabbied::<Factory>(b"create").unwrap() }
}
