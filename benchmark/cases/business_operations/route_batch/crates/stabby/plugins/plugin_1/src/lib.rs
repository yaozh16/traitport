//! Stabby implementation of route batch.
use api::Operation;

#[derive(Default)]
struct Service;
impl Operation for Service {
    extern "C" fn consume(
        &self,
        data: stabby::slice::Slice<'_, u64>,
        indices: stabby::slice::Slice<'_, u32>,
    ) -> u64 {
        indices
            .iter()
            .fold(0u64, |a, &j| a.rotate_left(3) ^ data[j as usize])
    }
}

/// Build an owned object for the checked Stabby loader.
#[stabby::export]
pub extern "C" fn create() -> api::Object {
    stabby::boxed::Box::new(Service::default()).into()
}
