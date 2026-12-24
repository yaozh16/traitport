//! Stabby implementation of atomic batch.
use api::Operation;

#[derive(Default)]
struct Service {
    value: u64,
}
impl Operation for Service {
    extern "C" fn write(&mut self, values: stabby::slice::Slice<'_, u64>, atomic: bool) -> u64 {
        // In prefix mode each write is visible even if a later item fails.
        let mut next = self.value;
        for &value in values.iter() {
            if value == 0 {
                return self.value;
            }
            next = next.rotate_left(3) ^ value;
            if !atomic {
                self.value = next;
            }
        }
        self.value = next;
        next
    }
}

/// Build an owned object for the checked Stabby loader.
#[stabby::export]
pub extern "C" fn create() -> api::Object {
    stabby::boxed::Box::new(Service::default()).into()
}
