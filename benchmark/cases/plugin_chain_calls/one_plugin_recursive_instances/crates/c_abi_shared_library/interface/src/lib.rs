//! Public contract and image binding for this case and implementation only.
#[repr(C)]
pub struct Factory {
    pub create:
        unsafe extern "C" fn(depth: u32, path: *const u8, length: usize, seed: u64) -> *mut (),
    pub call: unsafe extern "C" fn(*const (), input: *const [u64; 2]) -> u64,
    pub destroy: unsafe extern "C" fn(*mut ()),
}
pub struct Object {
    pub state: *mut (),
    pub factory: &'static Factory,
}
impl Object {
    #[inline]
    pub fn call(&self, input: &[u64; 2]) -> u64 {
        unsafe { (self.factory.call)(self.state, input) }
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

/// Construct an instance in the selected image and pass along the path for its child.
pub fn create(factory: &'static Factory, depth: u32, path: &[u8], seed: u64) -> Object {
    Object {
        state: unsafe { (factory.create)(depth, path.as_ptr(), path.len(), seed) },
        factory,
    }
}
