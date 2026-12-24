//! Fidius implementation of assemble single.

use api::{__fidius_Operation, Operation};

struct Service;

#[fidius::plugin_impl(Operation)]
impl Operation for Service {
    fn apply(&self, x: u64) -> u64 {
        x.rotate_left(5) ^ 1
    }
}

fidius::fidius_plugin_registry!();
