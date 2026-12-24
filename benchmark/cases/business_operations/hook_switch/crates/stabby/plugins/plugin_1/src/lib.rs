//! Stabby implementation of hook switch.
use api::Operation;

#[derive(Default)]
struct Service;
impl Operation for Service {
    extern "C" fn before(&self, value: u64) -> api::Decision {
        match value % 8 {
            0 => api::Decision::Deny(value),
            1 => api::Decision::Rewrite(value ^ 71),
            _ => api::Decision::Pass,
        }
    }
}

/// Build an owned object for the checked Stabby loader.
#[stabby::export]
pub extern "C" fn create() -> api::Object {
    stabby::boxed::Box::new(Service::default()).into()
}
