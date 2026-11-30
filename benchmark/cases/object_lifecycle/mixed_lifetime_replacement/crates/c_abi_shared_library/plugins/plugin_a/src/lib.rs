//! Owned-field state and dispatch for this implementation.
struct Entry {
    value: u64,
    factor: u64,
}
struct Offsets {
    values: Vec<u64>,
}
pub struct PluginA {
    label: String,
    entries: Vec<Entry>,
    offsets: Offsets,
}
impl PluginA {
    pub fn new(seed: u64) -> Self {
        Self {
            label: String::from("customer"),
            entries: (0..8)
                .map(|i| Entry {
                    value: seed.wrapping_add(i * 17),
                    factor: i + 1,
                })
                .collect(),
            offsets: Offsets {
                values: (0..4).map(|i| seed.wrapping_add(i)).collect(),
            },
        }
    }
    pub fn calculate(&self, input: u64) -> u64 {
        let label_sum = self.label.bytes().map(u64::from).fold(0, u64::wrapping_add);
        let entry_sum = self
            .entries
            .iter()
            .map(|entry| entry.value.wrapping_mul(entry.factor))
            .fold(0, u64::wrapping_add);
        let offset_sum = self
            .offsets
            .values
            .iter()
            .copied()
            .fold(0, u64::wrapping_add);
        input
            .wrapping_add(label_sum)
            .wrapping_add(entry_sum)
            .wrapping_sub(offset_sum)
    }
}
impl Drop for PluginA {
    fn drop(&mut self) {
        // Keep the three owned allocations observable until this object's drop.
        std::hint::black_box((&self.label, &self.entries, &self.offsets.values));
    }
}

unsafe extern "C" fn create(seed: u64) -> *mut () {
    Box::into_raw(Box::new(PluginA::new(seed))).cast()
}
unsafe extern "C" fn call(state: *const (), input: u64) -> u64 {
    unsafe { &*state.cast::<PluginA>() }.calculate(input)
}
unsafe extern "C" fn destroy(state: *mut ()) {
    drop(unsafe { Box::from_raw(state.cast::<PluginA>()) });
}
#[no_mangle]
pub static FACTORY: api::Factory = api::Factory {
    create,
    call,
    destroy,
};
