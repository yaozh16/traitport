//! Fidius implementation of record batch.

use api::{__fidius_Operation, Operation};

struct Service;

#[fidius::plugin_impl(Operation)]
impl Operation for Service {
    fn inspect(&self, records: Vec<api::Record>) -> u64 {
        records.iter().fold(0u64, |h, r| {
            r.paths
                .iter()
                .flat_map(|s| s.as_bytes())
                .fold(h ^ r.id, |h, &b| h.rotate_left(3) ^ b as u64)
        })
    }
}

fidius::fidius_plugin_registry!();
