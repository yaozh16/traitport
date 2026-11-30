//! Plugin state and method implementation.
use std::{ptr, slice};

struct PluginA {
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
unsafe extern "C" fn create_collection(
    seeds: *const u64,
    states: *mut *const (),
    len: usize,
) -> *mut () {
    let seeds = unsafe { slice::from_raw_parts(seeds, len) };
    let objects: Box<[_]> = seeds.iter().copied().map(PluginA::new).collect();
    let allocation = Box::into_raw(objects).cast::<PluginA>();

    // The boxed slice keeps every object at a stable address until destruction.
    let states = unsafe { slice::from_raw_parts_mut(states, len) };
    for (index, state) in states.iter_mut().enumerate() {
        *state = unsafe { allocation.add(index) }.cast();
    }
    allocation.cast()
}
unsafe extern "C" fn call(state: *const (), input: u64) -> u64 {
    unsafe { &*state.cast::<PluginA>() }.calculate(input)
}
unsafe extern "C" fn destroy_collection(allocation: *mut (), len: usize) {
    let objects = ptr::slice_from_raw_parts_mut(allocation.cast::<PluginA>(), len);
    drop(unsafe { Box::from_raw(objects) });
}
#[no_mangle]
pub static FACTORY: api::Factory = api::Factory {
    create_collection,
    call,
    destroy_collection,
};
