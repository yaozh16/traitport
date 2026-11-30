//! Checked plugin factories and Stabby's closure abstraction for both callback cases.
use stabby::libloading::StabbyLibrary;
#[stabby::stabby]
pub trait PluginTraitA {
    extern "C" fn call(&self, input: u64) -> u64;
}
pub type Object = stabby::dynptr!(stabby::boxed::Box<dyn PluginTraitA>);
pub type Callback = stabby::dynptr!(stabby::boxed::Box<dyn stabby::closure::Call1<u64, u64>>);
pub type CallerFactory = unsafe extern "C" fn(seed: u64, callback: Callback) -> Object;
pub type TargetFactory = unsafe extern "C" fn(seed: u64) -> Object;

pub fn load_caller(path: &std::path::Path) -> CallerFactory {
    // Retain the image through destruction of its objects and their callbacks.
    let image = Box::leak(Box::new(unsafe { libloading::Library::new(path) }.unwrap()));
    unsafe { *image.get_stabbied::<CallerFactory>(b"create").unwrap() }
}
pub fn load_target(path: &std::path::Path) -> TargetFactory {
    let image = Box::leak(Box::new(unsafe { libloading::Library::new(path) }.unwrap()));
    unsafe { *image.get_stabbied::<TargetFactory>(b"create").unwrap() }
}
