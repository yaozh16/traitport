//! Stabby implementation of batch progress.
use api::Operation;

#[derive(Default)]
struct Service;
impl Operation for Service {
    extern "C" fn complete(&self, id: u64) -> bool {
        id % 8 != 3
    }
}

/// Build an owned object for the checked Stabby loader.
#[stabby::export]
pub extern "C" fn create() -> api::Object {
    stabby::boxed::Box::new(Service::default()).into()
}
