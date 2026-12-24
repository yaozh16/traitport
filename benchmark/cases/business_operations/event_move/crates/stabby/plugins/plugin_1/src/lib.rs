//! Stabby implementation of event move.
use api::Operation;

#[derive(Default)]
struct Service;
impl Operation for Service {
    // The plugin owns the event and drops its Stabby buffer on either return path.
    extern "C" fn append(&self, event: api::Event) -> api::Receipt {
        if event.id % 8 == 0 {
            api::Receipt::Rejected(event.id)
        } else {
            api::Receipt::Appended(
                event
                    .bytes
                    .iter()
                    .fold(event.id, |a, &b| a.wrapping_add(b as u64)),
            )
        }
    }
}

/// Build an owned object for the checked Stabby loader.
#[stabby::export]
pub extern "C" fn create() -> api::Object {
    stabby::boxed::Box::new(Service::default()).into()
}
