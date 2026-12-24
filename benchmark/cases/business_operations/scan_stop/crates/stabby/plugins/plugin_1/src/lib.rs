//! Stabby implementation of scan stop.
use api::Operation;
use api::VisitorDynMut;
#[derive(Default)]
struct Service;
impl Operation for Service {
    // Visit the empty marker and honor each host decision immediately.
    extern "C" fn scan(&self, seed: u64, mut visitor: api::Receiver<'_>) -> usize {
        if !visitor.visit((&[] as &[u8]).into()) {
            return 0;
        }
        for j in 0..64 {
            let row = seed.wrapping_add(j).to_le_bytes();
            if !visitor.visit(row.as_slice().into()) {
                return j as usize + 1;
            }
        }
        64
    }
}

/// Build an owned object for the checked Stabby loader.
#[stabby::export]
pub extern "C" fn create() -> api::Object {
    stabby::boxed::Box::new(Service::default()).into()
}
