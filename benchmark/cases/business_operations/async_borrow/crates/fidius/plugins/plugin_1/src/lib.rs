//! Fidius implementation of async borrow.

use api::{__fidius_Operation, Operation};

struct Service;

#[fidius::plugin_impl(Operation)]
impl Operation for Service {
    fn poll_request(&self, input: Option<([u8; 8], u64)>) -> Option<u64> {
        // The initial poll yields. The second poll carries the resumed inputs.
        let (request, context) = input?;
        Some(
            request
                .iter()
                .fold(context, |h, b| h.rotate_left(7) ^ u64::from(*b)),
        )
    }
}

fidius::fidius_plugin_registry!();
