//! Fidius implementation of effect plan.

use api::{__fidius_Operation, Operation};

struct Service;

#[fidius::plugin_impl(Operation)]
impl Operation for Service {
    fn classify(&self, id: u64) -> u64 {
        match id % 16 {
            2 => 2,
            11 => 1,
            _ => 0,
        }
    }
}

fidius::fidius_plugin_registry!();
