//! Fidius implementation of vector batch.

use api::{__fidius_Operation, Operation};

struct Service;

#[fidius::plugin_impl(Operation)]
impl Operation for Service {
    fn embed(&self, texts: Vec<String>, width: u64) -> Vec<Vec<f32>> {
        texts
            .iter()
            .map(|s| {
                let seed = s
                    .as_bytes()
                    .iter()
                    .fold(0u32, |a, &b| a.wrapping_add(b as u32));
                (0..width).map(|j| (seed + j as u32) as f32).collect()
            })
            .collect()
    }
}

fidius::fidius_plugin_registry!();
