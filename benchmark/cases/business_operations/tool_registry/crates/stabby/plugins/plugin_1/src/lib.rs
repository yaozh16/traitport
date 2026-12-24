//! Stabby implementation of tool registry.
use api::Operation;

#[derive(Default)]
struct Service;
impl Operation for Service {
    extern "C" fn describe(&self, id: u64, variant: u64) -> api::Spec {
        api::Spec {
            name: format!("tool-{}", if variant == 0 && id == 31 { 0 } else { id }).into(),
            id,
            executor: if variant == 1 && id == 31 { 0 } else { id },
        }
    }
}

/// Build an owned object for the checked Stabby loader.
#[stabby::export]
pub extern "C" fn create() -> api::Object {
    stabby::boxed::Box::new(Service::default()).into()
}
