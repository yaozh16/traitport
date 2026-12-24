//! Stabby implementation of record batch.
use api::Operation;

#[derive(Default)]
struct Service;
impl Operation for Service {
    extern "C" fn inspect(&self, records: stabby::slice::Slice<'_, api::Record>) -> u64 {
        records.iter().fold(0u64, |h, r| {
            r.paths
                .iter()
                .flat_map(|s| s.as_bytes())
                .fold(h ^ r.id, |h, &b| h.rotate_left(3) ^ b as u64)
        })
    }
}

/// Build an owned object for the checked Stabby loader.
#[stabby::export]
pub extern "C" fn create() -> api::Object {
    stabby::boxed::Box::new(Service::default()).into()
}
