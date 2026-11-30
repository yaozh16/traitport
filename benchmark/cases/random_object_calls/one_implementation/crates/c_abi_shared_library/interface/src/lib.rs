//! C ABI for a plugin-owned collection and its host-side state pointers.
#[repr(C)]
pub struct Factory {
    /// Read `len` seeds and fill `len` state pointers in the same order.
    /// Return the owning allocation for `destroy_collection`.
    pub create_collection:
        unsafe extern "C" fn(seeds: *const u64, states: *mut *const (), len: usize) -> *mut (),
    /// Use a state pointer from a live collection created by this factory.
    pub call: unsafe extern "C" fn(*const (), input: u64) -> u64,
    /// Release the allocation once using its original length.
    pub destroy_collection: unsafe extern "C" fn(allocation: *mut (), len: usize),
}
pub struct ObjectCollection {
    states: Vec<*const ()>,
    allocation: *mut (),
    factory: &'static Factory,
}
impl ObjectCollection {
    /// # Safety
    /// The factory must implement this interface and remain loaded.
    pub unsafe fn new(factory: &'static Factory, seeds: &[u64]) -> Self {
        let mut states = vec![std::ptr::null(); seeds.len()];
        let allocation = unsafe {
            (factory.create_collection)(seeds.as_ptr(), states.as_mut_ptr(), seeds.len())
        };
        Self {
            states,
            allocation,
            factory,
        }
    }

    #[inline]
    pub fn call(&self, index: usize, input: u64) -> u64 {
        unsafe { (self.factory.call)(self.states[index], input) }
    }
}
impl Drop for ObjectCollection {
    fn drop(&mut self) {
        unsafe { (self.factory.destroy_collection)(self.allocation, self.states.len()) }
    }
}
pub fn load(path: &std::path::Path) -> &'static Factory {
    // The process keeps the image loaded until after the collection is dropped.
    let image = Box::leak(Box::new(unsafe { libloading::Library::new(path) }.unwrap()));
    unsafe { &**image.get::<*const Factory>(b"FACTORY").unwrap() }
}
