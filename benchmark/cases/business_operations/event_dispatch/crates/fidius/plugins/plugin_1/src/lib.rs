//! Fidius implementation of event dispatch.

use api::{__fidius_Operation, Operation};

struct Service;

#[fidius::plugin_impl(Operation)]
impl Operation for Service {
    fn dispatch(&self, id: u64, fields: u64) -> u64 {
        id.rotate_left(7) ^ fields
    }
}

fidius::fidius_plugin_registry!();
