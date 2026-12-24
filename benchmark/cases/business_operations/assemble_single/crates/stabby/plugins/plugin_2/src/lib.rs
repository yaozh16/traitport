//! Stabby implementation of assemble single.
use api::Operation;

#[derive(Default)]
struct Service;
impl Operation for Service {
    extern "C" fn apply(&self, x: u64) -> u64 {
        x.rotate_left(5) ^ 2
    }
}

/// Build an owned object for the checked Stabby loader.
#[stabby::export]
pub extern "C" fn create() -> api::Object {
    stabby::boxed::Box::new(Service::default()).into()
}
