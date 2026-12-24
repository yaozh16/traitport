//! Fidius implementation of policy map.

use api::{__fidius_Operation, Operation};

struct Service;

#[fidius::plugin_impl(Operation)]
impl Operation for Service {
    fn evaluate(&self, fields: Vec<u8>) -> u64 {
        fields
            .iter()
            .fold(0u64, |h, &x| h.rotate_left(5) ^ u64::from(x))
    }
}

fidius::fidius_plugin_registry!();
