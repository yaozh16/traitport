//! Public contract and image binding for this case and implementation only.
use stabby::libloading::StabbyLibrary;
#[stabby::stabby]
pub trait PluginTraitA {
    extern "C" fn build(&self, request: u64) -> Report;
}
pub type Object = stabby::dynptr!(stabby::boxed::Box<dyn PluginTraitA>);
pub type Factory = unsafe extern "C" fn(seed: u64) -> Object;
pub fn load(path: &std::path::Path) -> Factory {
    // Retain the image for the entire sample process, including object destruction.
    let image = Box::leak(Box::new(unsafe { libloading::Library::new(path) }.unwrap()));
    unsafe { *image.get_stabbied::<Factory>(b"create").unwrap() }
}

#[stabby::stabby]
pub struct Report {
    pub id: u64,
    pub title: stabby::string::String,
    pub tags: stabby::vec::Vec<stabby::string::String>,
    pub values: stabby::vec::Vec<u64>,
}
