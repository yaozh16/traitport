//! Stabby implementation of vector batch.
use api::Operation;

#[derive(Default)]
struct Service;
impl Operation for Service {
    extern "C" fn embed(
        &self,
        texts: stabby::slice::Slice<'_, stabby::string::String>,
        width: u64,
    ) -> stabby::vec::Vec<stabby::vec::Vec<f32>> {
        texts
            .iter()
            .map(|s| {
                let seed = s
                    .as_bytes()
                    .iter()
                    .fold(0u32, |a, &b| a.wrapping_add(b as u32));
                (0..width).map(|j| (seed + j as u32) as f32).collect()
            })
            .collect()
    }
}

/// Build an owned object for the checked Stabby loader.
#[stabby::export]
pub extern "C" fn create() -> api::Object {
    stabby::boxed::Box::new(Service::default()).into()
}
