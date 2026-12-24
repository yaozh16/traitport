//! Stabby implementation of policy map.
use api::Operation;

#[derive(Default)]
struct Service;
impl Operation for Service {
    extern "C" fn evaluate(&self, fields: stabby::slice::Slice<'_, u8>) -> u64 {
        fields
            .iter()
            .fold(0u64, |h, &x| h.rotate_left(5) ^ u64::from(x))
    }
}

/// Build an owned object for the checked Stabby loader.
#[stabby::export]
pub extern "C" fn create() -> api::Object {
    stabby::boxed::Box::new(Service::default()).into()
}
