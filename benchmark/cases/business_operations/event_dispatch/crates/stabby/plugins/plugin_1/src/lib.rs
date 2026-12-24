//! Stabby implementation of event dispatch.
use api::Operation;

#[derive(Default)]
struct Service;
impl Operation for Service {
    extern "C" fn handle(&self, id: u64, fields: u64) -> u64 {
        id.rotate_left(7) ^ fields
    }
}

/// Build an owned object for the checked Stabby loader.
#[stabby::export]
pub extern "C" fn create() -> api::Object {
    stabby::boxed::Box::new(Service::default()).into()
}
