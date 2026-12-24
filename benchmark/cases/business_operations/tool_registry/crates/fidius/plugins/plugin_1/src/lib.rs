//! Fidius implementation of tool registry.

use api::{__fidius_Operation, Operation};

struct Service;

#[fidius::plugin_impl(Operation)]
impl Operation for Service {
    fn describe(&self, id: u64, variant: u64) -> api::Spec {
        api::Spec {
            name: format!("tool-{}", if variant == 0 && id == 31 { 0 } else { id }),
            id,
            executor: if variant == 1 && id == 31 { 0 } else { id },
        }
    }
}

fidius::fidius_plugin_registry!();
