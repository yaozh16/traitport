//! Store the Wasm objects contiguously and call by linear-memory address.
#[repr(transparent)]
pub struct PluginA {
    seed: u64,
}
impl PluginA {
    fn new(seed: u64) -> Self {
        Self { seed }
    }
    fn calculate(&self, input: u64) -> u64 {
        input.wrapping_add(self.seed)
    }
}

pub struct PluginCollection {
    objects: Vec<PluginA>,
}

impl PluginCollection {
    fn new(first_seed: u64, count: u32) -> Self {
        let objects = (0..count)
            .map(|index| PluginA::new(first_seed.wrapping_add(u64::from(index))))
            .collect();
        Self { objects }
    }
}

#[no_mangle]
pub extern "C" fn create(first_seed: u64, count: u32) -> *mut PluginCollection {
    Box::into_raw(Box::new(PluginCollection::new(first_seed, count)))
}

/// # Safety
/// The handle must point to a live collection returned by `create`.
#[no_mangle]
pub unsafe extern "C" fn state_base(collection: *const PluginCollection) -> *const PluginA {
    unsafe { &*collection }.objects.as_ptr()
}

/// # Safety
/// The state must point to an object in a live collection.
#[no_mangle]
pub unsafe extern "C" fn call(state: *const PluginA, input: u64) -> u64 {
    unsafe { &*state }.calculate(input)
}

/// # Safety
/// The handle must have been returned by `create` and must be released only once.
#[no_mangle]
pub unsafe extern "C" fn destroy(collection: *mut PluginCollection) {
    drop(unsafe { Box::from_raw(collection) });
}
