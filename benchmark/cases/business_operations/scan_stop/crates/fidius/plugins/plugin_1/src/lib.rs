//! Fidius implementation of scan stop.

use api::{__fidius_Operation, Operation};

struct Service {
    visitor: api::VisitorClient,
}

impl Default for Service {
    fn default() -> Self {
        Self {
            visitor: api::VisitorClient::bound().unwrap(),
        }
    }
}

type Config = ();

impl Service {
    fn configure(_: Config) -> Self {
        Self::default()
    }
}

#[fidius::plugin_impl(Operation, config = Config)]
impl Operation for Service {
    fn scan(&self, seed: u64) -> usize {
        if !self.visitor.visit(&None).unwrap() {
            return 0;
        }
        // Stop before forming another row, counting the row that caused the stop.
        for j in 0..64 {
            let bytes = seed.wrapping_add(j).to_le_bytes();
            if !self.visitor.visit(&Some(bytes)).unwrap() {
                return j as usize + 1;
            }
        }
        64
    }
}

fidius::fidius_plugin_registry!();
