//! Public contract and image binding for this case and implementation only.
use stabby::libloading::StabbyLibrary;
#[stabby::stabby]
pub trait PluginTraitA {
    extern "C" fn call(&self, input: &[u64; 2]) -> u64;
}
pub type Object = stabby::dynptr!(stabby::boxed::Box<dyn PluginTraitA>);
pub type Factory =
    unsafe extern "C" fn(depth: u32, path: *const u8, length: usize, seed: u64) -> Object;
pub fn load(path: &std::path::Path) -> Factory {
    // Retain the image for the entire sample process, including object destruction.
    let image = Box::leak(Box::new(unsafe { libloading::Library::new(path) }.unwrap()));
    unsafe { *image.get_stabbied::<Factory>(b"create").unwrap() }
}

/// Construct an instance in the selected image and pass along the path for its child.
pub fn create(factory: Factory, depth: u32, path: &[u8], seed: u64) -> Object {
    unsafe { factory(depth, path.as_ptr(), path.len(), seed) }
}
