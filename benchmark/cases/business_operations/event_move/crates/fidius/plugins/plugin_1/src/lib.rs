//! Fidius implementation of event move.

use api::{__fidius_Operation, Operation};

struct Service;

#[fidius::plugin_impl(Operation)]
impl Operation for Service {
    fn append(&self, event: api::Event) -> api::Receipt {
        if event.id % 8 == 0 {
            api::Receipt::Rejected(event.id)
        } else {
            api::Receipt::Appended(
                event
                    .bytes
                    .iter()
                    .fold(event.id, |a, &b| a.wrapping_add(b as u64)),
            )
        }
    }
}

fidius::fidius_plugin_registry!();
