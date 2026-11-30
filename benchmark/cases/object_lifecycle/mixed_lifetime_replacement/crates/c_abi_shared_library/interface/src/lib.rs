//! Public contract and image binding for this case and implementation only.
#[repr(C)]
pub struct Factory {
    pub create: unsafe extern "C" fn(seed: u64) -> *mut (),
    pub call: unsafe extern "C" fn(*const (), input: u64) -> u64,
    pub destroy: unsafe extern "C" fn(*mut ()),
}
pub struct Object {
    state: *mut (),
    factory: &'static Factory,
}
impl Object {
    /// # Safety
    /// The trusted factory must create and destroy compatible state and obey its
    /// method borrow contracts. Its code must remain loaded through destruction.
    pub unsafe fn new(factory: &'static Factory, seed: u64) -> Self {
        Self {
            state: unsafe { (factory.create)(seed) },
            factory,
        }
    }
    #[inline]
    pub fn call(&self, input: u64) -> u64 {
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
