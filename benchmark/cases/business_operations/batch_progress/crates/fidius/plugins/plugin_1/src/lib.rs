//! Fidius implementation of batch progress.

use api::{__fidius_Operation, Operation};

struct Service;

#[fidius::plugin_impl(Operation)]
impl Operation for Service {
    fn complete(&self, id: u64) -> bool {
        id % 8 != 3
    }
}

fidius::fidius_plugin_registry!();
