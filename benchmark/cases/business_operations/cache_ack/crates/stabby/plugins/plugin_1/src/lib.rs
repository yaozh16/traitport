//! Stabby implementation of cache ack.
use api::Operation;

#[derive(Default)]
struct Service;
impl Operation for Service {
    extern "C" fn submit(
        &self,
        keys: stabby::slice::Slice<'_, stabby::string::String>,
        id: u64,
    ) -> api::Ack {
        let digest = keys
            .iter()
            .fold(id, |h, s| h.rotate_left(7) ^ s.as_bytes()[0] as u64);
        match id % 8 {
            0 => api::Ack::Missing,
            1 => api::Ack::Rejected(digest),
            _ => api::Ack::Accepted(digest),
        }
    }
}

/// Build an owned object for the checked Stabby loader.
#[stabby::export]
pub extern "C" fn create() -> api::Object {
    stabby::boxed::Box::new(Service::default()).into()
}
