//! Fidius implementation of route batch.

use api::{__fidius_Operation, Operation};

struct Service;

#[fidius::plugin_impl(Operation)]
impl Operation for Service {
    fn consume(&self, data: Vec<u64>, indices: Vec<u32>) -> u64 {
        indices
            .iter()
            .fold(0u64, |a, &j| a.rotate_left(3) ^ data[j as usize])
    }
}

fidius::fidius_plugin_registry!();
