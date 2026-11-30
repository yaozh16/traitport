//! Stable ABI borrowed record fields and the inspector contract.

use stabby::libloading::StabbyLibrary;
#[stabby::stabby]
pub trait PluginTraitA {
    extern "C" fn inspect(&self, header: &Header<'_>, payload: &Payload<'_>) -> u64;
}
pub type Object = stabby::dynptr!(stabby::boxed::Box<dyn PluginTraitA>);
pub type Factory = unsafe extern "C" fn() -> Object;
pub fn load(path: &std::path::Path) -> Factory {
    // Retain the image for the entire sample process, including object destruction.
    let image = Box::leak(Box::new(unsafe { libloading::Library::new(path) }.unwrap()));
    unsafe { *image.get_stabbied::<Factory>(b"create").unwrap() }
}

#[stabby::stabby]
#[repr(C)]
pub struct Header<'a> {
    pub id: u64,
    pub title: stabby::str::Str<'a>,
}
#[stabby::stabby]
#[repr(C)]
pub struct Payload<'a> {
    pub tags: stabby::slice::Slice<'a, stabby::str::Str<'a>>,
    pub values: stabby::slice::Slice<'a, u64>,
}
#[stabby::stabby]
#[repr(C)]
pub struct Record<'a> {
    pub header: Header<'a>,
    pub payload: Payload<'a>,
}

pub use stabby::str::Str;
