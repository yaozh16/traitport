//! Fidius implementation of hook switch.

use api::{__fidius_Operation, Operation};

struct Service;

#[fidius::plugin_impl(Operation)]
impl Operation for Service {
    fn before(&self, value: u64) -> api::Decision {
        match value % 8 {
            0 => api::Decision::Deny(value),
            1 => api::Decision::Rewrite(value ^ 71),
            _ => api::Decision::Pass,
        }
    }
}

fidius::fidius_plugin_registry!();
