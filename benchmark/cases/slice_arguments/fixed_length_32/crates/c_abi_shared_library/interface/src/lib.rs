//! Public contract and image binding for this case and implementation only.
#[repr(C)]
pub struct Factory {
    pub create: unsafe extern "C" fn(seed: u64) -> *mut (),
    pub call: unsafe extern "C" fn(*const (), inputs: *const u64, length: usize) -> u64,
    pub destroy: unsafe extern "C" fn(*mut ()),
}
pub struct Object {
    pub state: *mut (),
    pub factory: &'static Factory,
}
impl Object {
    #[inline]
    pub fn call(&self, inputs: &[u64]) -> u64 {
        unsafe { (self.factory.call)(self.state, inputs.as_ptr(), inputs.len()) }
    }
}
impl Drop for Object {
    fn drop(&mut self) {
        unsafe { (self.factory.destroy)(self.state) }
    }
}
pub fn load(path: &std::path::Path) -> &'static Factory {
    // The process owns all loaded code until exit, after every object is dropped.
    let image = Box::leak(Box::new(unsafe { libloading::Library::new(path) }.unwrap()));
    unsafe { &**image.get::<*const Factory>(b"FACTORY").unwrap() }
}
