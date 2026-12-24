//! Stabby implementation of stream reset.
use api::Operation;
use api::VisitorDynMut;
#[derive(Default)]
struct Service;
impl Operation for Service {
    // Visit the empty marker and honor each host decision immediately.
    extern "C" fn stream(&self, seed: u64, mut visitor: api::Receiver<'_>) -> u64 {
        for j in 0..4 {
            if !visitor.visit((seed + j).to_le_bytes().as_slice().into()) {
                return 0;
            }
        }
        if !visitor.visit((&[] as &[u8]).into()) {
            return 0;
        }
        for j in 0..8 {
            if !visitor.visit((seed + j + 17).to_le_bytes().as_slice().into()) {
                return 0;
            }
        }
        seed + 24
    }
}

/// Build an owned object for the checked Stabby loader.
#[stabby::export]
pub extern "C" fn create() -> api::Object {
    stabby::boxed::Box::new(Service::default()).into()
}
