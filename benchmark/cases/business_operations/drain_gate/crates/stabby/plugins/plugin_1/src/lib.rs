//! Stabby implementation of drain gate.
use api::Operation;

#[derive(Default)]
struct Service {
    index: usize,
}
impl Operation for Service {
    extern "C" fn active(&mut self) -> usize {
        self.index = self.index.wrapping_add(1);
        (self.index >> 1) & 1
    }
    extern "C" fn pending(&self) -> bool {
        self.index & 1 != 0
    }
}

/// Build an owned object for the checked Stabby loader.
#[stabby::export]
pub extern "C" fn create() -> api::Object {
    stabby::boxed::Box::new(Service::default()).into()
}
